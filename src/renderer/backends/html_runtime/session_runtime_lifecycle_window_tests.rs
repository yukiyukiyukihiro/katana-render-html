use super::*;

pub(super) fn must_result<T, E>(result: Result<T, E>) -> T {
    assert!(result.is_ok());
    let mut values = result.into_iter().collect::<Vec<_>>();
    values.remove(0)
}

#[test]
fn scriptless_local_iframe_onload_uses_the_runtime_lifecycle_dispatch() {
    let snapshot = must_result(StaticHtmlRuntime.render(
        r#"<p id=status>Waiting</p><iframe data-krr-local-frame onload="document.getElementById('status').textContent = 'Ready'"></iframe>"#,
    ));

    assert!(
        snapshot.contains(r#"<p id="status">Ready</p>"#),
        "{snapshot}"
    );
}

#[test]
fn scriptless_image_onerror_uses_the_runtime_lifecycle_dispatch() {
    let snapshot = must_result(StaticHtmlRuntime.render(
        r#"<p id=status>Waiting</p><img src="data:image/png;base64,!" onerror="document.getElementById('status').textContent = 'Ready'">"#,
    ));

    assert!(
        snapshot.contains(r#"<p id="status">Ready</p>"#),
        "{snapshot}"
    );
}

#[test]
fn image_lifecycle_callback_can_add_an_iframe_for_the_same_window_load() {
    let snapshot = must_result(StaticHtmlRuntime.render(
        r#"<p id=status>Waiting</p><img id=image src="data:image/png;base64,!" onerror="const frame = document.createElement('iframe'); frame.setAttribute('data-krr-local-frame', ''); frame.onload = () => document.getElementById('status').textContent = 'Ready'; document.body.appendChild(frame)">"#,
    ));

    assert!(
        snapshot.contains(r#"<p id="status">Ready</p>"#),
        "{snapshot}"
    );
}

#[test]
fn iframe_lifecycle_callback_can_add_an_image_for_the_same_window_load() {
    let snapshot = must_result(StaticHtmlRuntime.render(
        r#"<p id=status>Waiting</p><iframe id=frame data-krr-local-frame onload="const image = document.createElement('img'); image.src = 'data:image/png;base64,!'; image.onerror = () => document.getElementById('status').textContent = 'Ready'; document.body.appendChild(image)"></iframe>"#,
    ));

    assert!(
        snapshot.contains(r#"<p id="status">Ready</p>"#),
        "{snapshot}"
    );
}

#[test]
fn removing_absent_lifecycle_attribute_preserves_property_handler() {
    let snapshot = must_result(StaticHtmlRuntime.render(
        r#"<p id=status>Waiting</p><iframe id=frame data-krr-local-frame></iframe><script>
            const frame = document.getElementById('frame');
            frame.onload = () => document.getElementById('status').textContent = 'Ready';
            frame.removeAttribute('onload');
        </script>"#,
    ));

    assert!(
        snapshot.contains(r#"<p id="status">Ready</p>"#),
        "{snapshot}"
    );
}

#[test]
fn removing_present_lifecycle_attribute_clears_property_handler() {
    let snapshot = must_result(StaticHtmlRuntime.render(
        r#"<p id=status>Waiting</p><iframe id=frame data-krr-local-frame onload="document.getElementById('status').textContent = 'Unexpected'"></iframe><script>
            const frame = document.getElementById('frame');
            frame.onload = () => document.getElementById('status').textContent = 'Ready';
            frame.removeAttribute('onload');
        </script>"#,
    ));

    assert!(
        snapshot.contains(r#"<p id="status">Waiting</p>"#),
        "{snapshot}"
    );
}

#[test]
fn dynamically_added_body_onload_uses_the_window_lifecycle_dispatch() {
    let snapshot = must_result(StaticHtmlRuntime.render(
        r#"<body><p id=status>Waiting</p><script>
            document.body.setAttribute('onload', "document.getElementById('status').textContent = 'Ready'");
        </script></body>"#,
    ));

    assert!(
        snapshot.contains(r#"<p id="status">Ready</p>"#),
        "{snapshot}"
    );
}

#[test]
fn replacing_body_onload_replaces_the_window_lifecycle_handler() {
    let snapshot = must_result(StaticHtmlRuntime.render(
        r#"<body onload="document.getElementById('status').textContent = 'Old'"><p id=status>Waiting</p><script>
            document.body.setAttribute('onload', "document.getElementById('status').textContent = 'New'");
        </script></body>"#,
    ));

    assert!(snapshot.contains(r#"<p id="status">New</p>"#), "{snapshot}");
}

#[test]
fn removing_body_onload_clears_the_window_lifecycle_handler() {
    let snapshot = must_result(StaticHtmlRuntime.render(
        r#"<body onload="document.getElementById('status').textContent = 'Unexpected'"><p id=status>Waiting</p><script>
            document.body.removeAttribute('onload');
        </script></body>"#,
    ));

    assert!(
        snapshot.contains(r#"<p id="status">Waiting</p>"#),
        "{snapshot}"
    );
}

#[test]
fn scriptless_document_without_lifecycle_handlers_skips_the_runtime() {
    let document = HtmlDocument::parse("<p>Static</p>");
    let scripts = must_result(document.inline_scripts());

    assert!(!StaticHtmlRuntime::requires_runtime(&document, &scripts));
}
