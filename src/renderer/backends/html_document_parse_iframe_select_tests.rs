use super::*;

#[test]
fn actual_select_parser_state_preserves_iframe_source_order() -> Result<(), String> {
    for (case, prefix) in SELECT_TRANSITION_CASES {
        let mut document = HtmlDocument::parse(&format!(
            "{prefix}<script id=after>afterSelect()</script><body onload=handler><iframe id=tail></iframe>"
        ));
        let real = actual_element(&mut document, "real")?;
        assert_html_iframe(&real, case);
        assert!(!has_html_select_ancestor(&real), "{case}");
        let after = actual_element(&mut document, "after")?;
        let tail = actual_element(&mut document, "tail")?;
        assert_eq!(document.source_order.len(), 3, "{case}");
        for (index, node) in [real, after, tail].iter().enumerate() {
            assert!(
                Rc::ptr_eq(&document.source_order[index], node),
                "{case}: {index}"
            );
        }
        assert_eq!(document.body_onload_source_order_index, Some(2), "{case}");
    }
    Ok(())
}

#[test]
fn actual_html_select_ancestor_sets_positive_branch() -> Result<(), String> {
    let mut document =
        HtmlDocument::parse("<select id=outer><option id=option>choice</option></select>");
    let select = actual_element(&mut document, "outer")?;
    let option = actual_element(&mut document, "option")?;

    assert!(!has_html_select_ancestor(&select));
    assert!(has_html_select_ancestor(&option));
    Ok(())
}

#[test]
fn actual_element_reports_missing_id() -> Result<(), String> {
    let mut document = HtmlDocument::parse("");
    let result = actual_element(&mut document, "missing");

    assert!(matches!(
        result,
        Err(error) if error == "actual DOM element #missing is missing"
    ));
    Ok(())
}

fn actual_element(document: &mut HtmlDocument, id: &str) -> Result<Handle, String> {
    let node_id = document
        .get_element_by_id(id)
        .ok_or_else(|| format!("actual DOM element #{id} is missing"))?;
    document.node(node_id)
}

fn assert_html_iframe(node: &Handle, case: &str) {
    assert!(
        matches!(
            &node.data,
            NodeData::Element { name, .. }
                if name.ns.as_str() == "http://www.w3.org/1999/xhtml"
                    && name.local.as_str() == "iframe"
        ),
        "actual DOM iframe must be HTML: {case}"
    );
}

fn has_html_select_ancestor(node: &Handle) -> bool {
    let mut current = node.clone();
    loop {
        let parent = current.parent.take();
        current.parent.set(parent.clone());
        let Some(parent) = parent.and_then(|parent| parent.upgrade()) else {
            return false;
        };
        if matches!(
            &parent.data,
            NodeData::Element { name, .. }
                if name.ns.as_str() == "http://www.w3.org/1999/xhtml"
                    && name.local.as_str() == "select"
        ) {
            return true;
        }
        current = parent;
    }
}

fn assert_following_real_iframe_order(document: &mut HtmlDocument) -> Result<(), String> {
    let real = actual_element(document, "real")?;
    assert_html_iframe(&real, "after select");
    assert!(!has_html_select_ancestor(&real));
    let real_index = document
        .source_order
        .iter()
        .position(|node| Rc::ptr_eq(node, &real));
    assert_eq!(document.body_onload_source_order_index, Some(1));
    assert_eq!(real_index, Some(1));
    Ok(())
}

#[test]
fn iframe_after_ignored_select_iframe_keeps_parser_order() -> Result<(), String> {
    let mut document = HtmlDocument::parse(
        r#"<select><iframe id=hidden></iframe></select><script>afterSelect()</script><body onload="handler"><iframe id=real>"#,
    );

    let hidden = actual_element(&mut document, "hidden")?;
    assert_html_iframe(&hidden, "select child");
    assert!(has_html_select_ancestor(&hidden));
    assert!(
        !document
            .source_order
            .iter()
            .any(|node| Rc::ptr_eq(node, &hidden))
    );
    assert_following_real_iframe_order(&mut document)
}

#[test]
fn multiple_ignored_select_iframes_keep_following_iframe_order() -> Result<(), String> {
    let mut document = HtmlDocument::parse(
        r#"<select><iframe id=hidden1></iframe><iframe id=hidden2></iframe></select><script>afterSelect()</script><body onload="handler"><iframe id=real>"#,
    );

    for id in ["hidden1", "hidden2"] {
        let hidden = actual_element(&mut document, id)?;
        assert_html_iframe(&hidden, id);
        assert!(has_html_select_ancestor(&hidden));
        assert!(
            !document
                .source_order
                .iter()
                .any(|node| Rc::ptr_eq(node, &hidden))
        );
    }
    assert_following_real_iframe_order(&mut document)
}
