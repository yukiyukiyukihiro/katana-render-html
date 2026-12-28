use super::super::StaticHtmlRuntime;
use super::{HtmlRuntimeError, LayoutMetric};

#[test]
fn layout_metrics_surfaces_observer_refresh_exceptions() {
    let mut session = start(
        "<p id=target>target</p><script>new IntersectionObserver(() => {}).observe(document.getElementById('target')); globalThis.__krrRefreshIntersectionObservers = () => { throw new Error('refresh'); };</script>",
    );
    let result = session.update_layout_metrics(320.0, 240.0, 0.0, []);
    assert!(matches!(
        result,
        Err(HtmlRuntimeError::JavaScriptException(message)) if message.contains("refresh")
    ));
}

#[test]
fn layout_metrics_timeout_discards_the_runtime() {
    let mut session = start(
        "<p id=target>target</p><script>new IntersectionObserver(() => {}).observe(document.getElementById('target')); globalThis.__krrRefreshIntersectionObservers = () => { for (;;) {} };</script>",
    );

    let result = session.update_layout_metrics(320.0, 240.0, 0.0, []);

    assert_eq!(result, Err(HtmlRuntimeError::ExecutionTimeout));
    assert!(session.isolate.is_none());
    assert!(session.context.is_none());
    assert!(matches!(
        session.update_layout_metrics(320.0, 240.0, 0.0, []),
        Err(HtmlRuntimeError::DomBridge(_))
    ));
}

#[test]
fn intersection_observer_defers_initial_notification_until_layout_metrics_exist()
-> Result<(), HtmlRuntimeError> {
    let mut session = start(
        r#"<p id="target">target</p><script>
            let notifications = 0;
            new IntersectionObserver((entries) => {
                notifications += 1;
                entries[0].target.setAttribute("data-notifications", notifications);
            }).observe(document.getElementById("target"));
        </script>"#,
    );

    assert!(
        !session.snapshot()?.contains("data-notifications"),
        "observer must not receive synthetic geometry before the first layout metrics update"
    );

    session.update_layout_metrics(320.0, 240.0, 0.0, [])?;

    assert!(
        session.snapshot()?.contains("data-notifications=\"1\""),
        "first layout metrics update must notify the observer"
    );
    Ok(())
}

fn intersection_observer_geometry_source() -> &'static str {
    r#"<p id="touching">touching</p><p id="zero">zero</p><p id="separated">separated</p><script>
        const observer = new IntersectionObserver((entries) => {
            for (const entry of entries) {
                entry.target.setAttribute(
                    "data-intersection",
                    `${entry.isIntersecting}:${entry.intersectionRatio}`,
                );
            }
        });
        for (const id of ["touching", "zero", "separated"]) {
            observer.observe(document.getElementById(id));
        }
    </script>"#
}

#[test]
fn layout_metrics_rejects_a_discarded_runtime() {
    let mut session = start(SCRIPTED_CONTENT);
    session.isolate = None;
    let result = session.update_layout_metrics(320.0, 240.0, 0.0, []);
    assert!(matches!(result, Err(HtmlRuntimeError::DomBridge(_))));
}

#[test]
fn layout_metrics_rejects_a_runtime_without_context() {
    let mut session = start(SCRIPTED_CONTENT);
    session.context = None;
    let result = session.update_layout_metrics(320.0, 240.0, 0.0, []);
    assert!(matches!(result, Err(HtmlRuntimeError::DomBridge(_))));
}

#[test]
fn snapshot_changed_surfaces_a_discarded_runtime() {
    let mut session = start(SCRIPTED_CONTENT);
    session.isolate = None;
    let result = session.snapshot_changed("");
    assert!(matches!(result, Err(HtmlRuntimeError::DomBridge(_))));
}

#[test]
fn observer_work_rejects_a_discarded_runtime() {
    let mut session = start(SCRIPTED_CONTENT);
    session.isolate = None;
    assert!(matches!(
        session.has_intersection_observer_work(),
        Err(HtmlRuntimeError::DomBridge(_))
    ));
}

const SCRIPTED_CONTENT: &str = "<p>content</p><script>void 0</script>";

#[path = "session_layout_metrics_observer_edge_tests.rs"]
mod observer_edge;
use observer_edge::start;
