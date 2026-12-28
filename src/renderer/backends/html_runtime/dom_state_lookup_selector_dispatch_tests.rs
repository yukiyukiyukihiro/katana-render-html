use super::*;

#[test]
fn lookup_element_query_selector_all_routes_to_parent_matches() {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse(
        "<div id=scope><p class=item>first</p><p class=item>second</p></div>",
    ));
    let root = state
        .document
        .borrow_mut()
        .get_element_by_id("scope")
        .map(|root| root.to_string());

    assert!(root.is_some_and(|root| matches!(
        state.lookup("elementQuerySelectorAll", &[root, ".item".to_string()]),
        Ok(DomValue::NodeIds(values)) if values.len() == 2
    )));
}

#[test]
fn dispatch_lookup_covers_real_selector_child_and_create_operations() {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse(
        "<main id=scope><p class=item>first</p><p class=item>second</p></main>",
    ));
    assert!(matches!(
        state.dispatch("querySelector", &["#scope".to_string()]),
        Ok(DomValue::NodeId(_))
    ));
    assert!(matches!(
        state.dispatch("querySelectorAll", &[".item".to_string()]),
        Ok(DomValue::NodeIds(values)) if values.len() == 2
    ));
    with_fixture_element(&state, "scope", |scope| {
        assert!(matches!(
            state.dispatch("firstElementChild", &[scope]),
            Ok(DomValue::NodeId(_))
        ));
        assert!(matches!(
            state.dispatch("createElement", &["article".to_string()]),
            Ok(DomValue::NodeId(_))
        ));
    });
}

#[test]
fn lookup_query_selector_returns_null_when_not_found_or_syntax_invalid() {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse(
        "<main><p id=\"target\">Item</p></main>",
    ));
    assert!(matches!(
        state.lookup("querySelector", &["main +".to_string()]),
        Ok(DomValue::Null)
    ));

    assert!(matches!(
        state.lookup("querySelector", &["#missing".to_string()]),
        Ok(DomValue::Null)
    ));
}

#[test]
fn lookup_element_query_selector_all_reports_missing_parent_as_error() {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse(
        "<main><p class=\"item\">Item</p></main>",
    ));

    assert!(matches!(
        state.lookup(
            "elementQuerySelectorAll",
            &["999".to_string(), ".item".to_string()],
        ),
        Err(error) if error.contains("HTML node 999")
    ));
}

#[test]
fn dispatch_lookup_rejects_missing_scoped_selector_arguments() {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse("<main><p>Item</p></main>"));
    assert!(matches!(
        state.dispatch("elementQuerySelector", &[]),
        Err(error) if error == "missing DOM argument 0"
    ));
}

#[test]
fn dispatch_lookup_rejects_non_numeric_scoped_node_ids() {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse("<main><p>Item</p></main>"));
    assert!(matches!(
        state.dispatch(
            "elementQuerySelectorAll",
            &["not-a-node".to_string(), "p".to_string()],
        ),
        Err(error) if error == "invalid HTML node id: not-a-node"
    ));
}

#[test]
fn dispatch_lookup_reports_unknown_numeric_child_node_ids() {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse("<main><p>Item</p></main>"));
    assert!(matches!(
        state.dispatch("firstElementChild", &["999".to_string()]),
        Err(error) if error == "HTML node 999 does not exist"
    ));
}

#[test]
fn lookup_child_and_create_element_operations_use_real_document_nodes() {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse(
        "<main id=scope><span>first</span><p>second</p></main>",
    ));
    with_fixture_element(&state, "scope", |scope| {
        assert!(matches!(
            state.lookup("firstElementChild", std::slice::from_ref(&scope)),
            Ok(DomValue::NodeId(_))
        ));
        assert!(matches!(
            state.lookup("lastElementChild", std::slice::from_ref(&scope)),
            Ok(DomValue::NodeId(_))
        ));
        assert!(matches!(
            state.lookup("createElement", &["article".to_string()]),
            Ok(DomValue::NodeId(_))
        ));
        assert!(matches!(
            state.lookup("elementQuerySelector", &[scope, "p".to_string()]),
            Ok(DomValue::NodeId(_))
        ));
    });
}
