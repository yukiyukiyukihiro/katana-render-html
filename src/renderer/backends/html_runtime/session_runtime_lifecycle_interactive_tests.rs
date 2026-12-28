use super::*;

#[test]
fn lifecycle_listener_exceptions_are_logged_as_non_fatal() {
    let source = must_result(HtmlBrowserSource::new(
        "<body><p id=marker></p><script>document.addEventListener('DOMContentLoaded', () => { \
         document.getElementById('marker').textContent = 'doc'; throw new Error('doc'); });\
         window.addEventListener('load', () => { document.getElementById('marker').textContent += 'load'; throw new Error('load'); });\
         </script>",
        "https://example.test/path/index.html",
    ));
    let session = must_result(StaticHtmlRuntime.start_interactive(&source));
    let snapshot = must_result(session.snapshot());
    assert!(snapshot.contains("<p id=\"marker\">docload</p>"));
}

#[test]
fn null_lifecycle_property_does_not_fall_back_to_content_attribute() {
    let snapshot = must_result(StaticHtmlRuntime.render(
        r#"<p id=status>Waiting</p><iframe id=frame data-krr-local-frame onload="document.getElementById('status').textContent = 'Unexpected'"></iframe><script>document.getElementById('frame').onload = null;</script>"#,
    ));

    assert!(
        snapshot.contains(r#"<p id="status">Waiting</p>"#),
        "{snapshot}"
    );
}

#[test]
fn empty_lifecycle_attribute_exposes_a_callable_noop_property() {
    let snapshot = must_result(StaticHtmlRuntime.render(
        r#"<p id=status>Waiting</p><iframe id=frame data-krr-local-frame onload=""></iframe><script>
            const frame = document.getElementById('frame');
            const status = document.getElementById('status');
            status.setAttribute('data-handler-type', typeof frame.onload);
            frame.onload(new Event('load'));
            status.textContent = 'Ready';
        </script>"#,
    ));

    assert!(
        snapshot.contains(r#"<p id="status" data-handler-type="function">Ready</p>"#),
        "{snapshot}"
    );
}

#[test]
fn lifecycle_attribute_stringifies_stateful_values_once_for_storage_and_handler() {
    let snapshot = must_result(StaticHtmlRuntime.render(
        r#"<p id=status>Waiting</p><iframe id=frame data-krr-local-frame></iframe><script>
            const frame = document.getElementById('frame');
            const status = document.getElementById('status');
            const values = ["status.textContent = 'first'", "status.textContent = 'second'"];
            let reads = 0;
            const source = { toString() { return values[reads++]; } };
            frame.setAttribute('onload', source);
            status.setAttribute('data-reads', reads);
            status.setAttribute('data-source', frame.getAttribute('onload'));
        </script>"#,
    ));

    assert!(
        snapshot.contains(
            r#"<p id="status" data-reads="1" data-source="status.textContent = 'first'">first</p>"#
        ),
        "{snapshot}"
    );
}

#[test]
fn run_interactive_lifecycle_scripts_executes_both_handlers() {
    let mut called = Vec::new();
    let result = StaticHtmlRuntime::run_interactive_lifecycle_scripts(
        "https://example.test/index.html",
        &mut |script, _source| {
            called.push(script.to_string());
            Ok(())
        },
    );
    assert!(result.is_ok());
    assert_eq!(
        called,
        vec!["krr-html-dom-content-loaded", "krr-html-window-load"]
    );
}

#[test]
fn static_microtasks_and_interactive_lifecycle_handlers_enforce_the_execution_budget() {
    let static_timeout =
        StaticHtmlRuntime.start("<script>Promise.resolve().then(() => { for (;;) {} });</script>");
    assert_eq!(
        static_timeout.err(),
        Some(HtmlRuntimeError::ExecutionTimeout)
    );

    let source = must_result(HtmlBrowserSource::new(
        "<script>document.addEventListener('DOMContentLoaded', () => { for (;;) {} });</script>",
        "https://example.test/index.html",
    ));
    let lifecycle_timeout = StaticHtmlRuntime.start_interactive(&source);
    assert_eq!(
        lifecycle_timeout.err(),
        Some(HtmlRuntimeError::ExecutionTimeout)
    );
}

#[test]
fn repeated_page_dom_callbacks_cannot_extend_the_execution_budget_indefinitely() {
    let result = StaticHtmlRuntime
        .start("<script>while (true) { __krr_dom('getElementById', 'missing'); }</script>");

    assert_eq!(result.err(), Some(HtmlRuntimeError::ExecutionTimeout));
}

#[test]
fn run_interactive_lifecycle_scripts_forwards_dom_content_loaded_error() {
    let result = StaticHtmlRuntime::run_interactive_lifecycle_scripts(
        "https://example.test/index.html",
        &mut |script, _source| Err(HtmlRuntimeError::JavaScriptCompile(script.to_string())),
    );
    assert!(matches!(
        result,
        Err(HtmlRuntimeError::JavaScriptCompile(message))
            if message == "krr-html-dom-content-loaded"
    ));
}

#[test]
fn run_interactive_lifecycle_scripts_forwards_window_load_error() {
    let result = StaticHtmlRuntime::run_interactive_lifecycle_scripts(
        "https://example.test/index.html",
        &mut |script, _source| match script {
            "krr-html-dom-content-loaded" => Ok(()),
            _ => Err(HtmlRuntimeError::JavaScriptCompile(script.to_string())),
        },
    );
    assert!(matches!(
        result,
        Err(HtmlRuntimeError::JavaScriptCompile(message))
            if message == "krr-html-window-load"
    ));
}
