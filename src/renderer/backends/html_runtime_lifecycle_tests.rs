use super::{HtmlRenderInput, HtmlRenderer};

type TestResult<T = ()> = Result<T, String>;

#[path = "html_runtime_lifecycle_body_tests.rs"]
mod body;

pub(super) const LATER_BODY_ONLOAD_CASES: &[(&str, &str, &str)] = &[
    (
        r#""#,
        r#"<body onload="document.getElementById('status').textContent = 'second'">"#,
        "first",
    ),
    (
        r#"window.onload = () => document.getElementById('status').textContent = 'author';"#,
        r#"<body onload="document.getElementById('status').textContent = 'first'">"#,
        "author",
    ),
    (
        r#"document.body.removeAttribute('onload');"#,
        r#"<body onload="document.getElementById('status').textContent = 'second'"><script>document.body.removeAttribute('onload');</script><body onload="document.getElementById('status').textContent = 'third'">"#,
        "third",
    ),
    (
        r#"document.body.removeAttribute('onload');"#,
        r#"<template><body onload="document.getElementById('status').textContent = 'second'"></template><select><body onload="document.getElementById('status').textContent = 'second'"></select>"#,
        "Waiting",
    ),
    (
        r#"document.body.removeAttribute('onload'); document.body.getAttribute = () => 'spoof'; document.body.setAttribute = () => {}; Object.defineProperty(document, 'body', { get: () => null }); document.querySelector = () => null; globalThis.__krr_dom = () => null;"#,
        r#"<body onload="document.getElementById('status').textContent = 'second'">"#,
        "second",
    ),
    (
        r#"const savedFunction = Function; const savedString = String; const savedApply = Reflect.apply; const statusCaptured = document.getElementById('status'); document.body.removeAttribute('onload'); globalThis.__krrInstallStaticBodyLoadHandler = () => {}; globalThis.Function = () => null; globalThis.String = () => 'spoof'; Reflect.apply = () => null;"#,
        r#"<body onload="statusCaptured.textContent = 'second'"><script>globalThis.Function = savedFunction; globalThis.String = savedString; Reflect.apply = savedApply;</script>"#,
        "second",
    ),
    (
        r#"const savedMapGet = Map.prototype.get; const savedMapSet = Map.prototype.set; const savedMapDelete = Map.prototype.delete; const savedWeakGet = WeakMap.prototype.get; const savedWeakSet = WeakMap.prototype.set; const statusCaptured = document.getElementById('status'); document.body.removeAttribute('onload'); Map.prototype.get = () => undefined; Map.prototype.set = () => {}; Map.prototype.delete = () => {}; WeakMap.prototype.get = () => undefined; WeakMap.prototype.set = () => {};"#,
        r#"<body onload="statusCaptured.textContent = 'second'"><script>Map.prototype.get = savedMapGet; Map.prototype.set = savedMapSet; Map.prototype.delete = savedMapDelete; WeakMap.prototype.get = savedWeakGet; WeakMap.prototype.set = savedWeakSet;</script>"#,
        "second",
    ),
    (
        r#"document.body.removeAttribute('onload'); window.authorCalls = 0; globalThis.__krrInstallStaticBodyLoadHandler = () => { window.authorCalls += 1; };"#,
        r#"<body onload="document.getElementById('status').textContent = `second:${window.authorCalls}`"><script>__krrInstallStaticBodyLoadHandler('author-source', true);</script>"#,
        "second:1",
    ),
];

#[test]
fn document_event_target_honors_once_remove_and_handle_event() -> TestResult {
    let output = render(
        r#"<p id=status></p><script>
const status = document.getElementById('status');
const removed = () => { status.textContent += 'removed|'; };
document.addEventListener('custom', removed);
document.removeEventListener('custom', removed);
document.addEventListener('custom', () => { status.textContent += 'once|'; }, { once: true });
document.dispatchEvent(new Event('custom'));
document.dispatchEvent(new Event('custom'));
document.addEventListener('DOMContentLoaded', { handleEvent(event) { status.textContent += `${event.type}|`; } });
</script>"#,
    )?;

    assert!(output.contains(">once|DOMContentLoaded|</p>"), "{output}");
    assert!(!output.contains("removed|"), "{output}");
    Ok(())
}

#[test]
fn dispatches_custom_property_handlers_through_the_visible_expando() -> TestResult {
    let output = render(
        r#"<p id=status></p><div id=target></div><script>
const status = document.getElementById('status');
const target = document.getElementById('target');
target.oncustom = () => { status.textContent = 'custom-property'; };
target.dispatchEvent(new Event('custom'));
</script>"#,
    )?;

    assert!(output.contains(">custom-property</p>"), "{output}");
    Ok(())
}

#[test]
fn lifecycle_handler_properties_receive_browser_state_and_event_target() -> TestResult {
    let output = render(
        r#"<p id=status></p><script>
const status = document.getElementById('status');
document.onreadystatechange = (event) => {
  status.textContent += `${document.readyState}:${event.target === document}|`;
};
window.onload = function (event) {
  status.textContent += `${document.readyState}:${event.target === window}:${this === window}`;
};
const nullableOptions = new Event('custom', null);
status.dataset.nullable = `${nullableOptions.bubbles}:${nullableOptions.cancelable}`;
</script>"#,
    )?;

    assert!(output.contains("data-nullable=\"false:false\""), "{output}");
    assert!(
        output.contains(">interactive:true|complete:true|complete:true:true</p>"),
        "{output}"
    );
    Ok(())
}

#[test]
fn routes_body_onload_through_the_window_load_lifecycle() -> TestResult {
    let output = render(
        r#"<body data-order="" onload="this.setAttribute('data-order', `${this.getAttribute('data-order')}body|`)"><p id=status></p><img src="data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==" onload="document.body.setAttribute('data-order', `${document.body.getAttribute('data-order')}resource|`)"><script>
window.onload = () => { document.getElementById('status').textContent = `${document.body.getAttribute('data-order')}window|`; };
</script></body>"#,
    )?;

    assert!(output.contains(">resource|window|</p>"), "{output}");
    Ok(())
}

#[test]
fn dispatches_scriptless_body_onload() -> TestResult {
    let output = render(
        r#"<body onload="document.getElementById('status').textContent = 'body-load'"><p id=status>waiting</p></body>"#,
    )?;

    assert!(output.contains(">body-load</p>"), "{output}");
    Ok(())
}

#[test]
fn body_onload_overrides_a_head_script_in_parser_order() -> TestResult {
    let output = render(
        r#"<head><script>window.onload = () => { document.getElementById('status').textContent = 'head'; };</script></head><body onload="document.getElementById('status').textContent = 'body'"><p id=status></p></body>"#,
    )?;

    assert!(output.contains(">body</p>"), "{output}");
    assert!(!output.contains(">head</p>"), "{output}");
    Ok(())
}

#[test]
fn body_script_overrides_body_onload_after_the_body_start_tag() -> TestResult {
    let output = render(
        r#"<head><script>window.onload = () => { document.getElementById('status').textContent = 'head'; };</script></head><body onload="document.getElementById('status').textContent = 'body'"><p id=status></p><script>window.onload = () => { document.getElementById('status').textContent = 'body-script'; };</script></body>"#,
    )?;

    assert!(output.contains(">body-script</p>"), "{output}");
    assert!(!output.contains(">body</p>"), "{output}");
    assert!(!output.contains(">head</p>"), "{output}");
    Ok(())
}

#[path = "html_runtime_lifecycle_dispatches_ready_tests.rs"]
mod dispatches_ready;
use dispatches_ready::render;
