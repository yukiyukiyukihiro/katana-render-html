use super::*;

#[test]
fn malformed_tree_invariants_fail_closed() {
    let detached = element("div");
    assert_panics(|| append_before_sibling(&detached, NodeOrText::AppendText("x".into())));
    assert_invalid_parent_links_fail_closed();
    assert_invalid_reparenting_fails_closed();

    let parent = element("div");
    let sibling = element("span");
    append_child(&parent, sibling.clone());
    append_before_sibling(&sibling, NodeOrText::AppendText("first".into()));
}

fn assert_invalid_parent_links_fail_closed() {
    let orphan = element("span");
    let expired_parent = element("div");
    orphan.parent.set(Some(Rc::downgrade(&expired_parent)));
    drop(expired_parent);
    assert_panics(|| {
        parent_and_index(&orphan);
    });

    let missing_child = element("span");
    let parent = element("div");
    missing_child.parent.set(Some(Rc::downgrade(&parent)));
    assert_panics(|| {
        parent_and_index(&missing_child);
    });
}

fn assert_invalid_reparenting_fails_closed() {
    let source = element("div");
    source.children.borrow_mut().push(element("span"));
    assert_panics(|| reparent_children(&source, &element("section")));

    let source = element("div");
    let child = element("span");
    let expired_parent = element("article");
    child.parent.set(Some(Rc::downgrade(&expired_parent)));
    source.children.borrow_mut().push(child);
    drop(expired_parent);
    assert_panics(|| reparent_children(&source, &element("section")));
}

#[test]
fn tree_sink_rejects_invalid_handle_kinds_and_covers_detached_insertions() {
    let dom = RcDom::default();
    let document = dom.get_document();
    let previous = element("div");
    let detached = element("span");
    dom.append(&document, NodeOrText::AppendNode(previous.clone()));
    dom.append_based_on_parent_node(
        &detached,
        &previous,
        NodeOrText::AppendText("fallback".into()),
    );
    assert_eq!(previous.children.borrow().len(), 1);
    dom.create_element(html_name("div"), Vec::new(), ElementFlags::default());

    assert_non_template_handles_panic(&dom, &document);
    assert_non_element_handles_panic(&dom, &document);
}

fn assert_non_template_handles_panic(dom: &RcDom, document: &super::super::super::Handle) {
    assert_panics(|| {
        dom.get_template_contents(document);
    });
    let plain_element = element("div");
    assert_panics(|| {
        dom.get_template_contents(&plain_element);
    });
}

fn assert_non_element_handles_panic(dom: &RcDom, document: &super::super::super::Handle) {
    assert_panics(|| {
        dom.elem_name(document);
    });
    assert_panics(|| {
        dom.add_attrs_if_missing(document, Vec::new());
    });
    assert_panics(|| {
        dom.is_mathml_annotation_xml_integration_point(document);
    });
    assert_panics(|| {
        dom.maybe_clone_an_option_into_selectedcontent(document);
    });
}
