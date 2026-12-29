use super::HtmlDocument;
use super::HtmlDocumentScript;
use markup5ever_rcdom::{Handle, NodeData};
use std::rc::Rc;

const SELECT_TRANSITION_CASES: [(&str, &str); 6] = [
    (
        "table row",
        "<table><select><tr><td><iframe id=real></iframe></td></tr></table>",
    ),
    (
        "table section",
        "<table><select><tbody><tr><td><iframe id=real></iframe></td></tr></tbody></table>",
    ),
    (
        "table end",
        "<table><select></table><iframe id=real></iframe>",
    ),
    ("nested select", "<select><select><iframe id=real></iframe>"),
    (
        "closed nested select",
        "<select><select></select><iframe id=real></iframe>",
    ),
    (
        "foreign select",
        "<svg><select><foreignObject><iframe id=real></iframe></foreignObject></select></svg>",
    ),
];

#[test]
fn inline_scripts_keep_executable_types_and_reject_external_sources() -> Result<(), String> {
    let document = HtmlDocument::parse(
        "<script type=application/json>ignored()</script><script>run()</script>",
    );
    let scripts = document.inline_scripts()?;
    assert!(matches!(
        scripts.as_slice(),
        [HtmlDocumentScript::Source(source)] if source == "run()"
    ));
    let external = HtmlDocument::parse("<script src=\"https://example.test/app.js\"></script>");
    assert!(external.inline_scripts().is_err());
    Ok(())
}

#[test]
fn iframe_after_closed_select_keeps_source_order() {
    let document = HtmlDocument::parse(
        r#"<select><iframe></iframe></select><script>afterSelect()</script><body onload="handler"><iframe></iframe>"#,
    );

    assert_eq!(document.body_onload_script_index(), Some(1));
    assert_eq!(document.body_onload_source_order_index, Some(1));
    assert_eq!(document.source_order.len(), 2);
}

#[test]
fn iframe_after_implicitly_closed_select_keeps_source_order() {
    let document = HtmlDocument::parse(
        r#"<select><input><iframe></iframe><script>afterSelect()</script><body onload="handler"><iframe></iframe>"#,
    );

    assert_eq!(document.body_onload_script_index(), Some(1));
    assert_eq!(document.body_onload_source_order_index, Some(2));
    assert_eq!(document.source_order.len(), 3);
}

#[test]
fn iframe_after_nested_select_keeps_source_order() {
    let document = HtmlDocument::parse(
        r#"<select><select><iframe></iframe><script>afterSelect()</script><body onload="handler"><iframe></iframe>"#,
    );

    assert_eq!(document.body_onload_script_index(), Some(1));
    assert_eq!(document.body_onload_source_order_index, Some(2));
    assert_eq!(document.source_order.len(), 3);
}

#[test]
fn iframe_after_closed_nested_select_keeps_source_order() {
    let document = HtmlDocument::parse(
        r#"<select><select></select><iframe></iframe><script>afterSelect()</script><body onload="handler"><iframe></iframe>"#,
    );

    assert_eq!(document.body_onload_script_index(), Some(1));
    assert_eq!(document.body_onload_source_order_index, Some(2));
    assert_eq!(document.source_order.len(), 3);
}

#[test]
fn repeated_foreign_body_and_frameset_tokens_do_not_rescan_html_siblings() {
    const TOKEN_COUNT: usize = 8_000;
    let mut source = String::from("<html>");
    source.push_str(&"<!-- sibling noise -->".repeat(TOKEN_COUNT));
    source.push_str("<head></head><body><script>beforeHandler()</script><svg>");
    for _ in 0..TOKEN_COUNT {
        source.push_str(r#"<body onload="foreignBody"/><frameset onload="foreignFrameset"/>"#);
    }
    source.push_str(r#"</svg><body onload="handler">"#);

    let document = HtmlDocument::parse(&source);

    assert_eq!(document.body_onload_script_index(), Some(1));
}

#[path = "html_document_parse_onload_body_tests.rs"]
mod onload_body;

#[path = "html_document_parse_iframe_select_tests.rs"]
mod iframe_select;
