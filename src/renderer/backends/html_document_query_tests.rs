use super::HtmlDocument;

#[test]
fn query_selector_returns_none_for_invalid_selector_syntax() -> Result<(), String> {
    let mut document = HtmlDocument::parse("<main><p id=target>Item</p></main>");
    let node = document
        .get_element_by_id("target")
        .ok_or("target node must exist")?;

    assert!(document.query_selector("main +").is_none());
    assert!(document.query_selector_from(node, "main +")?.is_none());
    assert!(document.query_selector_all("main +").is_empty());
    Ok(())
}

#[test]
fn element_only_dom_operations_reject_document_root() {
    let mut document = HtmlDocument::parse("<p>Original</p>");
    assert_eq!(
        document.anchor_href_attribute(1),
        Err("tagName target is not an element".into())
    );
    assert_eq!(
        document.tag_name(1),
        Err("tagName target is not an element".into())
    );
    assert_eq!(
        document.insert_adjacent_text(1, "beforeend", "text"),
        Err("insertAdjacentText target is not an element".into())
    );
    assert_eq!(
        document.insert_adjacent_html(1, "beforeend", "<b>text</b>"),
        Err("insertAdjacentHTML target is not an element".into())
    );
    assert_eq!(
        document.anchor_href_attribute(9999),
        Err("HTML node 9999 does not exist".into())
    );
}

#[test]
fn svg_tag_name_and_hidden_property_keep_namespace_semantics() -> Result<(), String> {
    let mut document = HtmlDocument::parse(
        "<svg><linearGradient id=gradient hidden></linearGradient><a id=svg-anchor href='#target'></a></svg>",
    );
    let gradient = document.get_element_by_id("gradient").ok_or("gradient")?;
    let anchor = document
        .get_element_by_id("svg-anchor")
        .ok_or("svg anchor")?;

    assert_eq!(document.tag_name(gradient)?, "linearGradient");
    assert_eq!(document.hidden_property(gradient)?, None);
    assert_eq!(document.tag_name(anchor)?, "a");
    assert_eq!(document.anchor_href_attribute(anchor)?, None);
    Ok(())
}

#[test]
fn node_queries_reject_unknown_ids_and_invalid_selectors() -> Result<(), String> {
    let mut document = HtmlDocument::parse("<main><a id=anchor></a></main>");
    let anchor = document.get_element_by_id("anchor").ok_or("anchor")?;
    let missing = u64::MAX;
    assert!(document.tag_name(missing).is_err());
    assert!(document.hidden_property(missing).is_err());
    assert!(document.query_selector_from(missing, "a").is_err());
    assert!(document.query_selector_all_from(missing, "a").is_err());
    assert!(
        document
            .query_selector_all_from(anchor, "main +")?
            .is_empty()
    );
    Ok(())
}
