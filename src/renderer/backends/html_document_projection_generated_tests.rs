const OWNER_NODE: u64 = 7;

use super::super::super::{EMBEDDED_SVG_MARKUP_ATTRIBUTE, HtmlDocument, HtmlDocumentNode};
use std::collections::HashMap;

#[test]
fn generated_url_content_projects_an_image_without_styling_the_host() {
    let document = HtmlDocument::parse(
        "<style>.target:after{content:url('data:image/svg+xml,<svg/>');width:40px}</style><div class=target></div>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let host = find_element(&nodes, "div");
    assert!(host.is_some_and(host_has_no_style_attribute));
    assert!(host.is_some_and(host_has_generated_svg_after));
}

#[test]
fn generated_svg_content_decodes_percent_and_base64_data_urls() -> Result<(), String> {
    for source in [
        "data:image/svg+xml,%3Csvg%20width%3D%2210%22%3E%3C/svg%3E",
        "data:image/svg+xml;base64,PHN2ZyB3aWR0aD0iMTAiPjwvc3ZnPg==",
    ] {
        assert_generated_svg_data_node(source)?;
    }
    Ok(())
}

fn assert_generated_svg_data_node(source: &str) -> Result<(), String> {
    let node = super::generated_image_node(OWNER_NODE, 2, source.to_string());
    let node = format!("{node:?}");
    assert!(
        node.contains("tag: \"svg\""),
        "expected projected image to be svg"
    );
    assert!(
        node.contains(EMBEDDED_SVG_MARKUP_ATTRIBUTE),
        "expected embedded svg markup attribute"
    );
    Ok(())
}

#[test]
fn generated_node_id_slots_are_calculated_for_fallback_images() -> Result<(), String> {
    let node = super::generated_image_node(9, 2, "https://example.com/logo.png".to_string());
    let node = format!("{node:?}");
    let generated_node_id = super::generated_node_id(9, 2);
    assert!(
        node.contains("tag: \"img\""),
        "expected fallback node to be img"
    );
    assert!(node.contains("src"), "expected img source attribute");
    assert!(node.contains(&format!("node_id: {generated_node_id}")));
    Ok(())
}

#[test]
fn take_embedded_svg_text_nodes_are_ignored() {
    assert!(super::take_embedded_svg(HtmlDocumentNode::Text("plain".to_string())).is_none());
    let wrapper = HtmlDocumentNode::Element {
        node_id: 1,
        tag: "div".to_string(),
        attributes: Vec::new(),
        children: vec![HtmlDocumentNode::Text("plain".to_string())],
    };
    assert!(super::take_embedded_svg(wrapper).is_none());
}

#[test]
fn non_svg_data_url_is_not_parsed_as_svg_payload() {
    assert!(super::decoded_svg_data("data:image/jpeg,abc").is_none());
}

#[test]
fn find_element_skips_text_nodes_in_recursive_search() {
    let nodes = vec![
        HtmlDocumentNode::Text("ignore".to_string()),
        HtmlDocumentNode::Element {
            node_id: 1,
            tag: "section".to_string(),
            attributes: Vec::new(),
            children: vec![HtmlDocumentNode::Element {
                node_id: 2,
                tag: "target".to_string(),
                attributes: Vec::new(),
                children: Vec::new(),
            }],
        },
    ];

    assert!(matches!(
        find_element(&nodes, "target"),
        Some(HtmlDocumentNode::Element { .. })
    ));
}

#[test]
fn text_returns_none_if_first_child_is_not_text() {
    assert_eq!(
        text(Some(&HtmlDocumentNode::Element {
            node_id: 1,
            tag: "div".to_string(),
            attributes: Vec::new(),
            children: vec![HtmlDocumentNode::Element {
                node_id: 2,
                tag: "child".to_string(),
                attributes: Vec::new(),
                children: Vec::new(),
            }],
        })),
        None
    );
}

fn text(node: Option<&HtmlDocumentNode>) -> Option<&str> {
    match node? {
        HtmlDocumentNode::Text(text) => Some(text),
        HtmlDocumentNode::Element { children, .. } => match children.first()? {
            HtmlDocumentNode::Text(text) => Some(text),
            HtmlDocumentNode::Element { .. } => None,
        },
    }
}

#[path = "html_document_projection_generated_node_svg_tests.rs"]
mod node_svg;
use node_svg::{find_element, host_has_generated_svg_after, host_has_no_style_attribute};
