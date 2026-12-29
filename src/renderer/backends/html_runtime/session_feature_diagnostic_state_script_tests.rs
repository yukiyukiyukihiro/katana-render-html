use super::*;

pub(super) fn observe_state(
    session: &mut StaticHtmlRuntimeSession,
    expression: &str,
) -> Result<serde_json::Value, String> {
    session.observe_feature_state(expression)
}

#[test]
fn state_observation_preserves_selector_miss_and_nonserializable_errors() -> Result<(), String> {
    let source = HtmlBrowserSource::new(
        "<p id=state>ready</p>",
        "https://example.test/selector-miss.html",
    )
    .map_err(test_error)?;
    let mut session = StaticHtmlRuntime
        .start_interactive(&source)
        .map_err(test_error)?;
    assert_eq!(
        observe_state(&mut session, "document.querySelector('#missing')")?,
        serde_json::Value::Null
    );
    let error = observe_state(
        &mut session,
        "document.querySelector('#missing').textContent",
    )
    .err()
    .ok_or("missing selector dereference must return Err")?;
    assert!(!error.is_empty());
    Ok(())
}

pub(super) fn with_success<T, E>(result: Result<T, E>, context: &str, action: impl FnOnce(T)) {
    assert!(
        result.is_ok_and(|value| {
            action(value);
            true
        }),
        "{context} must succeed"
    );
}

fn with_fixture_session(
    html: &str,
    origin: &str,
    action: impl FnOnce(super::super::StaticHtmlRuntimeSession),
) {
    with_success(
        HtmlBrowserSource::new(html, origin),
        "fixture source",
        |source| {
            with_success(
                StaticHtmlRuntime.start_interactive(&source),
                "fixture session",
                action,
            );
        },
    );
}

#[test]
fn state_observation_reads_actual_dom_and_rejects_script_errors() {
    with_fixture_session(
        "<p id=state>before</p><script>document.getElementById('state').textContent='after'</script>",
        "https://example.test/fixture.html",
        |mut session| {
            with_success(
                observe_state(
                    &mut session,
                    "({value:document.getElementById('state').textContent})",
                ),
                "updated DOM observation",
                |state| assert_eq!(state, json!({"value":"after"})),
            );
            assert!(observe_state(&mut session, "missingVariable.value").is_err());
        },
    );
}

#[test]
fn data_script_blocks_are_preserved_without_execution_or_external_loading() {
    let html = "<script type='application/json' src='missing-private.json'>{\"value\":1}</script><script type='TEXT/JAVASCRIPT'>document.body.dataset.ready='yes'</script><script type='text/javascript;charset=utf-8'>invalid javascript:</script>";
    with_success(
        HtmlBrowserSource::new(html, "https://example.test/fixture.html"),
        "fixture source",
        |source| {
            for interactive in [false, true] {
                let result = if interactive {
                    StaticHtmlRuntime.start_interactive(&source)
                } else {
                    StaticHtmlRuntime.start(html)
                };
                with_success(result, "data script session", |mut session| {
                    assert_data_script_state(&mut session);
                });
            }
        },
    );
}

fn assert_data_script_state(session: &mut super::super::StaticHtmlRuntimeSession) {
    with_success(
        observe_state(session, "document.body.dataset.ready"),
        "executed script state",
        |state| {
            assert_eq!(state, json!("yes"));
        },
    );
    with_success(
        observe_state(
            session,
            "document.querySelector('script').getAttribute('src')",
        ),
        "unloaded data script source",
        |state| assert_eq!(state, json!("missing-private.json")),
    );
}

#[test]
fn append_preserves_node_identity_and_literal_text_in_argument_order() {
    with_fixture_session(
        "<div id=root></div><script>const root=document.getElementById('root');const child=document.createElement('b');child.textContent='node';root.append('<literal>',child,null,12);</script>",
        "https://example.test/append.html",
        |mut session| {
            with_success(
                observe_state(
                    &mut session,
                    "({text:root.textContent,identity:root.querySelector('b')===child,html:root.innerHTML})",
                ),
                "append DOM observation",
                |state| {
                    assert_eq!(
                        state,
                        json!({"text":"<literal>nodenull12","identity":true,"html":"&lt;literal&gt;<b>node</b>null12"})
                    )
                },
            );
        },
    );
}
