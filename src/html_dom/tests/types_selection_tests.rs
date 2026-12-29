use super::*;

#[test]
fn selectedcontent_clones_selected_option_subtree() {
    let dom = RcDom::default();
    let select = element("select");
    let selectedcontent = element("selectedcontent");
    let option = selected_option();
    let option_text = text("chosen");
    append_selectedcontent_fixture(&dom, &select, &selectedcontent, &option, option_text);
    assert!(select.selectedcontent().is_some());

    dom.maybe_clone_an_option_into_selectedcontent(&option);

    assert_eq!(selectedcontent.children.borrow().len(), 2);
    assert!(!std::rc::Rc::ptr_eq(
        &selectedcontent.children.borrow()[0],
        &option.children.borrow()[0]
    ));
    assert_cloned_subtree_parent_path(&dom.document, &select, &selectedcontent, &option);
}

#[test]
fn selectedcontent_clone_does_not_share_template_contents() {
    let (selectedcontent, source_template, source_contents) = selectedcontent_template_fixture();
    let cloned_template = selectedcontent.children.borrow()[0].clone();
    let cloned_contents = template_contents(&cloned_template);
    assert!(!std::rc::Rc::ptr_eq(&cloned_contents, &source_contents));
    assert!(parent_of(&cloned_contents).is_none());
    replace_text(&cloned_contents.children.borrow()[0], "changed");
    assert_text(&source_contents.children.borrow()[0], "source");
    assert_nested_template_is_independent(&source_template, &cloned_template);
}

fn selectedcontent_template_fixture() -> (
    super::super::super::Handle,
    super::super::super::Handle,
    super::super::super::Handle,
) {
    let dom = RcDom::default();
    let select = element("select");
    let selectedcontent = element("selectedcontent");
    let option = selected_option();
    let template = element("template");
    let source_contents = Node::new(NodeData::Document);
    append_child(&source_contents, text("source"));
    append_child(&source_contents, template_with_contents("nested"));
    set_template_contents(&template, source_contents.clone());
    append_child(&option, template.clone());
    append_selectedcontent_fixture(&dom, &select, &selectedcontent, &option, text("chosen"));
    dom.maybe_clone_an_option_into_selectedcontent(&option);
    (selectedcontent, template, source_contents)
}
