use super::{LATER_BODY_ONLOAD_CASES, TestResult, render};

#[test]
fn later_duplicate_body_onload_survives_earlier_attribute_removal() -> TestResult {
    let output = render(
        r#"<body onload="document.getElementById('status').textContent = 'first-body'"><p id=status>Waiting</p><script>document.body.removeAttribute('onload'); globalThis.__krrInstallStaticBodyLoadHandler = () => {};</script><body onload="document.getElementById('status').textContent = 'later-body'">"#,
    )?;

    assert!(output.contains(">later-body</p>"), "{output}");
    Ok(())
}

#[test]
fn later_duplicate_body_onload_uses_native_dom_after_method_overrides() -> TestResult {
    let output = render(
        r#"<body><p id=status>Waiting</p><script>document.body.removeAttribute('onload'); document.body.getAttribute = () => null; document.body.setAttribute = () => {};</script><body onload="document.getElementById('status').textContent = 'later-body'">"#,
    )?;

    assert!(output.contains(">later-body</p>"), "{output}");
    Ok(())
}

#[test]
fn removed_earlier_body_onload_is_not_restored_by_duplicate_body_without_onload() -> TestResult {
    let output = render(
        r#"<body onload="document.getElementById('status').textContent = 'old-body'"><p id=status>Waiting</p><script>document.body.removeAttribute('onload');</script><body>"#,
    )?;

    assert!(output.contains(">Waiting</p>"), "{output}");
    assert!(!output.contains(">old-body</p>"), "{output}");
    Ok(())
}

#[test]
fn earlier_body_onload_mutation_survives_later_duplicate_body_token() -> TestResult {
    let output = render(
        r#"<body><p id=status>Waiting</p><script>document.body.setAttribute('onload', "document.getElementById('status').textContent = 'script-body'");</script><body onload="document.getElementById('status').textContent = 'token-body'">"#,
    )?;

    assert!(output.contains(">script-body</p>"), "{output}");
    assert!(!output.contains(">token-body</p>"), "{output}");
    Ok(())
}

const STATIC_ATTRIBUTE_BODY_ONLOAD_CASE: (&str, &str, &str) = (
    r#"document.body.removeAttribute('onload'); document.body.setAttribute('onload', "document.getElementById('status').textContent = 'attribute'");"#,
    r#"<body onload="document.getElementById('status').textContent = 'second'">"#,
    "attribute",
);

#[test]
fn later_duplicate_body_onload_preserves_live_handlers_and_parser_order() -> TestResult {
    let first = "document.getElementById('status').textContent = 'first'";
    for (middle, later, expected) in LATER_BODY_ONLOAD_CASES[..2]
        .iter()
        .chain(std::iter::once(&STATIC_ATTRIBUTE_BODY_ONLOAD_CASE))
        .chain(LATER_BODY_ONLOAD_CASES[2..].iter())
    {
        let source = format!(
            r#"<body onload="{first}"><p id=status>Waiting</p><script>{middle}</script>{later}"#
        );
        let output = render(&source)?;
        assert!(
            output.contains(&format!(">{expected}</p>")),
            "{source}: {output}"
        );
    }
    Ok(())
}

#[test]
fn body_onload_getter_keeps_the_window_handler_after_its_visible_property_is_deleted() -> TestResult
{
    let output = render(
        r#"<body><p id=status>unchanged</p><script>
const status = document.getElementById('status');
const handler = () => { status.textContent = document.body.onload === handler ? 'body-window-handler' : 'mismatch'; };
window.onload = handler;
delete window.onload;
</script></body>"#,
    )?;

    assert!(output.contains(">body-window-handler</p>"), "{output}");
    assert!(!output.contains(">mismatch</p>"), "{output}");
    Ok(())
}

#[path = "html_runtime_lifecycle_body_handler_deleting_tests.rs"]
mod handler_deleting;
