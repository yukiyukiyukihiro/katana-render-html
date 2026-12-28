use markup5ever::interface::tree_builder::TreeSink;
use markup5ever::{Attribute, QualName, local_name, ns};
use tendril::StrTendril;

use super::super::tree::append_child;
use super::super::{Node, NodeData, RcDom};
use super::{assert_panics, element, parent_of, text};

struct RetainedTemplateFixture {
    parent: Option<super::super::Handle>,
    child: super::super::Handle,
    child_descendant: super::super::Handle,
    contents: super::super::Handle,
    contents_descendant: super::super::Handle,
}

#[test]
fn dropping_parent_preserves_retained_child_and_template_subtrees() {
    let mut fixture = retained_template_fixture();
    drop(fixture.parent.take());
    assert_retained_template_subtrees(fixture);
}

fn retained_template_fixture() -> RetainedTemplateFixture {
    let parent = Node::new(NodeData::Document);
    let child = element("template");
    let child_descendant = text("retained child");
    let contents = Node::new(NodeData::Document);
    let contents_descendant = text("retained template child");
    append_child(&child, child_descendant.clone());
    append_child(&contents, contents_descendant.clone());
    if let NodeData::Element {
        template_contents, ..
    } = &child.data
    {
        *template_contents.borrow_mut() = Some(contents.clone());
    }
    append_child(&parent, child.clone());
    RetainedTemplateFixture {
        parent: Some(parent),
        child,
        child_descendant,
        contents,
        contents_descendant,
    }
}

fn assert_retained_template_subtrees(fixture: RetainedTemplateFixture) {
    assert!(std::rc::Rc::ptr_eq(
        &fixture.child.children.borrow()[0],
        &fixture.child_descendant
    ));
    assert!(std::rc::Rc::ptr_eq(
        &fixture.contents.children.borrow()[0],
        &fixture.contents_descendant
    ));
    let NodeData::Element {
        template_contents, ..
    } = &fixture.child.data
    else {
        unreachable!("fixture creates an element")
    };
    assert!(
        template_contents
            .borrow()
            .as_ref()
            .is_some_and(|contents| std::rc::Rc::ptr_eq(contents, &fixture.contents))
    );
}

#[test]
fn dropping_unretained_template_drains_template_contents() {
    let parent = Node::new(NodeData::Document);
    let template = element("template");
    let contents = Node::new(NodeData::Document);
    let contents_weak = std::rc::Rc::downgrade(&contents);
    let NodeData::Element {
        template_contents, ..
    } = &template.data
    else {
        unreachable!("fixture creates an element")
    };
    *template_contents.borrow_mut() = Some(contents);
    append_child(&parent, template);

    drop(parent);

    assert!(contents_weak.upgrade().is_none());
}

#[path = "types_selection_tests.rs"]
mod selection;

fn template_with_contents(value: &str) -> super::super::Handle {
    let template = element("template");
    let contents = Node::new(NodeData::Document);
    append_child(&contents, text(value));
    set_template_contents(&template, contents);
    template
}

fn set_template_contents(template: &super::super::Handle, contents: super::super::Handle) {
    let NodeData::Element {
        template_contents, ..
    } = &template.data
    else {
        unreachable!("fixture creates a template")
    };
    *template_contents.borrow_mut() = Some(contents);
}

fn template_contents(template: &super::super::Handle) -> super::super::Handle {
    let NodeData::Element {
        template_contents, ..
    } = &template.data
    else {
        unreachable!("fixture creates a template")
    };
    let Some(contents) = template_contents.borrow().clone() else {
        unreachable!("fixture assigns template contents")
    };
    contents
}

fn assert_nested_template_is_independent(
    source_template: &super::super::Handle,
    cloned_template: &super::super::Handle,
) {
    let source_nested = template_contents(source_template).children.borrow()[1].clone();
    let cloned_nested = template_contents(cloned_template).children.borrow()[1].clone();
    assert!(!std::rc::Rc::ptr_eq(
        &template_contents(&source_nested),
        &template_contents(&cloned_nested),
    ));
}

fn replace_text(node: &super::super::Handle, value: &str) {
    let NodeData::Text { contents } = &node.data else {
        unreachable!("fixture creates text")
    };
    *contents.borrow_mut() = StrTendril::from_slice(value);
}

fn assert_text(node: &super::super::Handle, value: &str) {
    let NodeData::Text { contents } = &node.data else {
        unreachable!("fixture creates text")
    };
    assert_eq!(contents.borrow().as_ref(), value);
}

#[path = "types_selected_descendant_tests.rs"]
mod selected_descendant;
use selected_descendant::{
    append_selectedcontent_fixture, assert_cloned_subtree_parent_path, selected_option,
};
