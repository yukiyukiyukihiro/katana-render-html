use super::super::StaticHtmlRuntime;
use super::super::types::{HtmlNodeId, HtmlRuntimeError, HtmlRuntimeEvent};
use super::StaticHtmlRuntimeSession;

type LayoutMetric = (u64, f32, f32, f32, f32, f32);
const OBSERVED_TARGET_COUNT: usize = 3;
const OBSERVED_TARGET_SIZE: f32 = 10.0;
const HIDDEN_TARGET_X: f32 = 20.0;
const REMOVED_TARGET_X: f32 = 40.0;

#[test]
fn v8_termination_during_url_update_discards_the_runtime() -> Result<(), HtmlRuntimeError> {
    let mut session = start("<p>Page remains in the same session</p><script>void 0</script>");
    let next_url = "https://example.test/next";
    session.update_document_url(next_url)?;
    let handle = session
        .isolate
        .as_ref()
        .ok_or_else(|| HtmlRuntimeError::DomBridge("fixture isolate missing".to_owned()))?
        .thread_safe_handle();
    assert!(handle.terminate_execution());
    assert_eq!(
        session.update_document_url("https://example.test/terminated"),
        Err(HtmlRuntimeError::ExecutionTimeout)
    );
    assert!(session.isolate.is_none());
    assert!(session.context.is_none());
    Ok(())
}

fn observed_target_boxes(
    visible: u64,
    hidden: u64,
    removed: u64,
) -> [LayoutMetric; OBSERVED_TARGET_COUNT] {
    [
        observed_target_box(visible, 0.0),
        observed_target_box(hidden, HIDDEN_TARGET_X),
        observed_target_box(removed, REMOVED_TARGET_X),
    ]
}

fn observed_target_box(node_id: u64, x: f32) -> LayoutMetric {
    (
        node_id,
        x,
        0.0,
        OBSERVED_TARGET_SIZE,
        OBSERVED_TARGET_SIZE,
        0.0,
    )
}

fn assert_observer_transition(
    session: &StaticHtmlRuntimeSession,
    hidden: &str,
    removed: &str,
) -> Result<(), HtmlRuntimeError> {
    let snapshot = session.snapshot()?;
    assert!(snapshot.contains(&format!(r#"data-hidden="{hidden}""#)));
    assert!(snapshot.contains(&format!(r#"data-removed="{removed}""#)));
    Ok(())
}

fn disconnected_observer_source() -> &'static str {
    r#"<p id="target">target</p><script>
        const observer = new IntersectionObserver(() => {});
        observer.observe(document.getElementById("target"));
        observer.disconnect();
        globalThis.__krrRefreshIntersectionObservers = () => { throw new Error("unexpected refresh"); };
    </script>"#
}

fn late_observer_source() -> &'static str {
    r#"<p id="target">target</p><script>
        const target = document.getElementById("target");
        const observer = new IntersectionObserver((entries) => {
            target.setAttribute("data-intersection", `${entries[0].isIntersecting}:${entries[0].intersectionRatio}`);
        });
        target.addEventListener("click", () => observer.observe(target));
    </script>"#
}

fn prepare_exception_source() -> &'static str {
    r#"<script>globalThis.__krrPrepareIntersectionObservers = () => { throw new Error("prepare"); };</script>"#
}

fn prepare_timeout_source() -> &'static str {
    r#"<script>globalThis.__krrPrepareIntersectionObservers = () => { for (;;) {} };</script>"#
}

#[path = "session_layout_metrics_intersection_observer_hidden_tests.rs"]
mod observer_hidden;
use observer_hidden::start;
