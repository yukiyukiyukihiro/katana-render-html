use super::*;

#[test]
fn rejects_inner_html_on_the_document_root() {
    let mut document = HtmlDocument::parse("<p id=target>Visible</p>");

    let result = document.set_inner_html(1, "<span>replacement</span>");

    assert!(matches!(result, Err(error) if error.contains("not an element")));
}

#[test]
fn rejects_inner_html_on_missing_node() {
    let mut document = HtmlDocument::parse("<p id=target>Visible</p>");

    assert_eq!(
        document.set_inner_html(999, "<span>replacement</span>"),
        Err("HTML node 999 does not exist".to_string())
    );
}

#[test]
fn replaces_element_inner_html_with_parsed_fragment_children() -> Result<(), String> {
    let mut document = HtmlDocument::parse("<div id=target>Visible</div>");
    let target = document
        .get_element_by_id("target")
        .ok_or_else(|| "target element was not indexed".to_string())?;

    document
        .set_inner_html(target, "<span>replacement</span>")
        .map_err(|error| format!("unexpected test error: {error}"))?;

    assert_eq!(
        document
            .inner_html(target)
            .map_err(|error| format!("unexpected test error: {error}"))?,
        "<span>replacement</span>".to_string()
    );
    Ok(())
}

#[test]
fn list_inner_html_attaches_items_without_a_document_wrapper() -> Result<(), String> {
    let mut document = HtmlDocument::parse("<ul id=target></ul>");
    let target_id = document
        .get_element_by_id("target")
        .ok_or_else(|| "target element was not indexed".to_string())?;

    document
        .set_inner_html(target_id, "<li id=item>Task</li>")
        .map_err(|error| format!("unexpected test error: {error}"))?;

    let target = document
        .node(target_id)
        .map_err(|error| format!("unexpected test error: {error}"))?;
    let children = target.children.borrow();
    assert_eq!(children.len(), 1);
    assert!(
        matches!(
            &children[0].data,
            NodeData::Element { name, .. } if name.local.as_str() == "li"
        ),
        "fragment child was not a list item"
    );
    assert!(document.get_element_by_id("item").is_some());
    Ok(())
}

#[test]
fn inner_html_rejects_missing_node() {
    let document = HtmlDocument::parse("<p id=target>Visible</p>");

    assert_eq!(
        document.inner_html(999),
        Err("HTML node 999 does not exist".to_string())
    );
}

#[test]
fn fragment_mutations_reject_missing_nodes() {
    let cases = FRAGMENT_MUTATIONS;
    for (name, mutation) in cases {
        let mut document = HtmlDocument::parse("<p id=target>Visible</p>");
        let result = match mutation {
            FragmentMutation::SetInnerHtml => document.set_inner_html(999, "<b>x</b>"),
            FragmentMutation::InsertAdjacentHtml => {
                document.insert_adjacent_html(999, "beforeend", "<b>x</b>")
            }
            FragmentMutation::InsertAdjacentText => {
                document.insert_adjacent_text(999, "beforeend", "x")
            }
        };
        assert_eq!(
            result,
            Err("HTML node 999 does not exist".to_string()),
            "{name}"
        );
    }
}

#[test]
fn fragment_root_prefers_body_when_present() {
    let dom = parse_document(RcDom::default(), Default::default())
        .one("<html><body><span>body</span></body></html>");
    let root = fragment_root(&dom.document);

    assert!(
        matches!(&root.data, markup5ever_rcdom::NodeData::Element { name, .. } if name.local.as_str() == "body")
    );
}

#[test]
fn fragment_root_uses_html_as_the_fragment_container_without_a_body() {
    let dom = parse_fragment_for_element(
        RcDom::default(),
        Default::default(),
        fragment_context(
            html5ever::QualName::new(None, html5ever::ns!(html), html5ever::local_name!("ul")),
            Vec::new(),
        ),
        false,
        None,
    )
    .one("<li>item</li>");
    let root = fragment_root(&dom.document);

    assert!(matches!(&root.data, NodeData::Element { name, .. } if name.local.as_str() == "html"));
}

#[test]
fn fragment_root_falls_back_to_document_without_body() {
    let dom = RcDom::default();
    let root = fragment_root(&dom.document);

    assert!(Rc::ptr_eq(&root, &dom.document));
}
