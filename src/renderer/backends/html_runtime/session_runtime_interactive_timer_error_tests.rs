use super::*;

#[test]
fn timer_advance_normalizes_non_finite_elapsed_input() -> Result<(), String> {
    let mut session = StaticHtmlRuntime
        .start("<main>timer boundary</main>")
        .map_err(test_error)?;
    assert!(!session.advance_timers(f64::NAN).map_err(test_error)?);
    Ok(())
}

#[test]
fn timer_exception_propagates_as_typed_runtime_error() -> Result<(), String> {
    let mut session = StaticHtmlRuntime
        .start("<script>setTimeout(() => { throw new Error('timer failure') }, 1)</script>")
        .map_err(test_error)?;
    let error = session
        .advance_timers(1.0)
        .err()
        .ok_or("timer exception must propagate")?;
    assert!(matches!(
        error,
        super::super::HtmlRuntimeError::JavaScriptException(_)
    ));
    Ok(())
}

#[test]
fn timer_callbacks_observe_promise_microtasks_in_both_pumps() -> Result<(), String> {
    use crate::renderer::backends::html_browser::HtmlBrowserSource;

    let source = HtmlBrowserSource::new(
        r#"<p id="state"></p><script>
          const state = document.getElementById('state');
          let ready = false;
          setTimeout(() => { state.textContent += 'A'; Promise.resolve().then(() => { ready = true; state.textContent += 'B'; }); }, 0);
          setTimeout(() => { state.textContent += ready ? 'C' : 'X'; }, 0);
          setTimeout(() => {
            state.textContent += 'D'; ready = false;
            Promise.resolve().then(() => { ready = true; state.textContent += 'E'; });
            setTimeout(() => { state.textContent += ready ? 'G' : 'X'; }, 0);
          }, 1);
          setTimeout(() => { state.textContent += ready ? 'F' : 'X'; }, 1);
        </script>"#,
        "https://example.test/timers.html",
    ).map_err(|error| error.to_string())?;
    let mut session = StaticHtmlRuntime
        .start_interactive(&source)
        .map_err(test_error)?;
    let initial = session.snapshot().map_err(test_error)?;
    assert!(initial.contains(">ABC</p>"), "{initial}");
    assert!(session.advance_timers(1.0).map_err(test_error)?);
    let advanced = session.snapshot().map_err(test_error)?;
    assert!(advanced.contains(">ABCDEFG</p>"), "{advanced}");
    Ok(())
}

pub(super) fn test_error(error: super::super::HtmlRuntimeError) -> String {
    error.to_string()
}

#[test]
fn timer_microtasks_share_the_execution_budget() -> Result<(), String> {
    let mut session = StaticHtmlRuntime
        .start(
            "<script>setTimeout(() => Promise.resolve().then(() => { for (;;) {} }), 1);</script>",
        )
        .map_err(test_error)?;
    assert!(matches!(
        session.advance_timers(1.0),
        Err(super::super::HtmlRuntimeError::ExecutionTimeout)
    ));
    assert_runtime_discarded(&session);
    Ok(())
}

#[test]
fn focus_update_timeout_discards_the_runtime() -> Result<(), String> {
    let mut session = StaticHtmlRuntime
        .start("<script>globalThis.__krrSetFocusedNodeId = () => { for (;;) {} };</script>")
        .map_err(test_error)?;
    assert!(matches!(
        session.set_active_element(None),
        Err(super::super::HtmlRuntimeError::ExecutionTimeout)
    ));
    assert_runtime_discarded(&session);
    Ok(())
}

fn assert_runtime_discarded(session: &super::super::super::StaticHtmlRuntimeSession) {
    assert!(session.context.is_none());
    assert!(session.isolate.is_none());
}

#[test]
fn test_error_preserves_real_runtime_failure() -> Result<(), String> {
    let mut session = StaticHtmlRuntime
        .start("<script>setTimeout(() => { throw new Error('typed-runtime-error') }, 1)</script>")
        .map_err(test_error)?;
    let error = session
        .advance_timers(1.0)
        .err()
        .ok_or("script error missing")?;
    assert!(matches!(
        &error,
        super::super::HtmlRuntimeError::JavaScriptException(_)
    ));
    assert!(test_error(error).contains("typed-runtime-error"));
    Ok(())
}

#[test]
fn dom_ready_timer_exception_does_not_prevent_window_load() -> Result<(), String> {
    use crate::renderer::backends::html_browser::HtmlBrowserSource;

    let source = HtmlBrowserSource::new(
        r#"<p id="state"></p><script>
          setTimeout(() => { throw new Error('ready timer'); }, 0);
          window.addEventListener('load', () => {
            document.getElementById('state').textContent = 'loaded';
          });
        </script>"#,
        "https://example.test/index.html",
    )
    .map_err(|error| error.to_string())?;
    let session = StaticHtmlRuntime
        .start_interactive(&source)
        .map_err(test_error)?;
    assert!(
        session
            .snapshot()
            .map_err(test_error)?
            .contains(">loaded</p>")
    );
    Ok(())
}
