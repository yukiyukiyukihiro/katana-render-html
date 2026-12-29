use super::*;

#[test]
fn dispatches_document_and_window_lifecycle_events_in_browser_order() -> TestResult {
    let output = render(
        r#"<p id=status></p><script>
const status = document.getElementById('status');
const events = [`script:${document.readyState}`];
document.addEventListener('readystatechange', () => events.push(`state:${document.readyState}`));
document.addEventListener('DOMContentLoaded', function (event) {
  events.push(`dom:${document.readyState}:${event.type}:${event.target === document}:${this === document}`);
  Promise.resolve().then(() => events.push(`microtask:${document.readyState}`));
});
window.addEventListener('load', function (event) {
  events.push(`load:${document.readyState}:${event.target === window}:${this === window}`);
  status.textContent = events.join('|');
});
</script>"#,
    )?;

    assert!(
        output.contains(
            "script:loading|state:interactive|dom:interactive:DOMContentLoaded:true:true|microtask:interactive|state:complete|load:complete:true:true"
        ),
        "{output}"
    );
    Ok(())
}

#[test]
fn dispatches_resource_events_before_the_complete_ready_state() -> TestResult {
    let output = render(
        r#"<p id=status></p><iframe data-krr-local-frame onload="document.getElementById('status').textContent += `frame:${document.readyState}|`"></iframe><img src="data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==" onload="document.getElementById('status').textContent += `image:${document.readyState}|`"><img src="data:image/png;base64,!" onerror="document.getElementById('status').textContent += `error:${document.readyState}|`"><script>document.addEventListener('readystatechange', () => { if (document.readyState === 'complete') document.getElementById('status').textContent += 'complete|'; });</script>"#,
    )?;

    assert!(
        output.contains(">frame:interactive|image:interactive|error:interactive|complete|</p>"),
        "{output}"
    );
    Ok(())
}

#[test]
fn iframe_load_handler_failure_does_not_interrupt_lifecycle_dispatch() -> TestResult {
    let output = render(
        r#"<p id=status></p><iframe data-krr-local-frame onload="throw new Error('frame failed')"></iframe><iframe data-krr-local-frame onload="document.getElementById('status').textContent += 'later-frame|' "></iframe><img src="data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==" onload="document.getElementById('status').textContent += 'image|' "><script>
document.addEventListener('readystatechange', () => { if (document.readyState === 'complete') document.getElementById('status').textContent += 'complete|'; });
window.addEventListener('load', () => { document.getElementById('status').textContent += 'window-load|'; });
</script>"#,
    )?;

    assert!(
        output.contains(">later-frame|image|complete|window-load|</p>"),
        "{output}"
    );
    Ok(())
}

#[test]
fn dispatches_load_for_local_iframes_added_by_a_lifecycle_handler() -> TestResult {
    let output = render(
        r#"<p id=status></p><iframe id=seed data-krr-local-frame></iframe><script>
const status = document.getElementById('status');
document.getElementById('seed').addEventListener('load', () => {
  status.textContent += 'seed|';
  const frame = document.createElement('iframe');
  frame.setAttribute('data-krr-local-frame', '');
  frame.addEventListener('load', () => { status.textContent += 'dynamic|'; });
  document.body.appendChild(frame);
});
window.addEventListener('load', () => { status.textContent += 'window|'; });
</script>"#,
    )?;

    assert!(output.contains(">seed|dynamic|window|</p>"), "{output}");
    Ok(())
}

#[test]
fn body_onload_uses_a_single_window_load_dispatch() -> TestResult {
    let output = render(
        r#"<body onload="document.getElementById('status').textContent = `captures:${captures}:target:${event.target === window}:this:${this === document.body}`"><p id=status></p><script>
let captures = 0;
window.addEventListener('load', () => { captures += 1; }, true);
</script></body>"#,
    )?;

    assert!(
        output.contains(">captures:1:target:true:this:true</p>"),
        "{output}"
    );
    Ok(())
}

#[test]
fn dispatches_scriptless_element_ready_state_handlers() -> TestResult {
    let output = render(
        r#"<p id=status></p><iframe data-krr-local-frame onreadystatechange="document.getElementById('status').textContent += `${document.readyState}|`"></iframe>"#,
    )?;

    assert!(output.contains(">interactive|complete|</p>"), "{output}");
    Ok(())
}

#[test]
fn document_ready_state_handler_failure_does_not_interrupt_element_ready_state_dispatch()
-> TestResult {
    let output = render(
        r#"<p id=status></p><iframe data-krr-local-frame onreadystatechange="document.getElementById('status').textContent += `${document.readyState}|`"></iframe><script>document.onreadystatechange = () => { throw new Error('document ready state failed'); };</script>"#,
    )?;

    assert!(output.contains(">interactive|complete|</p>"), "{output}");
    Ok(())
}

#[test]
fn reports_document_lifecycle_listener_failures() {
    assert!(matches!(
        render(
            "<script>document.addEventListener('DOMContentLoaded', () => { throw new Error('lifecycle failed'); });</script>"
        ),
        Err(message)
            if message.contains("JavaScript exception")
                && message.contains("lifecycle failed")
                && message.contains("inline-script:1:")
    ));
}

pub(super) fn render(source: &str) -> TestResult<String> {
    HtmlRenderer
        .render(&HtmlRenderInput {
            source: source.to_string(),
        })
        .map(|output| output.content)
        .map_err(|error| format!("HTML runtime must render test fixture: {error}"))
}
