use super::{HtmlDocumentNode, TableIntrinsic, table_no_wrap_text_width};
use crate::renderer::backends::html_document::HtmlDocument;
use crate::renderer::backends::html_interactive::style::CssStyle;
use std::collections::HashMap;

#[test]
fn code_child_uses_user_agent_monospace_for_intrinsic_measurement() {
    let inherited = CssStyle::browser_default();
    let code = HtmlDocumentNode::Element {
        node_id: 10,
        tag: "code".to_string(),
        attributes: Vec::new(),
        children: vec![HtmlDocumentNode::Text("documents.example".to_string())],
    };
    let cell = HtmlDocumentNode::Element {
        node_id: 9,
        tag: "td".to_string(),
        attributes: Vec::new(),
        children: vec![code.clone()],
    };
    assert_eq!(
        super::child_style(&code, &inherited).font_family,
        "monospace"
    );
    assert!(TableIntrinsic::min_content_width(&cell, &inherited) > 0.0);
}

#[test]
fn empty_inline_element_has_zero_intrinsic_width() {
    let node = HtmlDocumentNode::Element {
        node_id: 11,
        tag: "td".to_string(),
        attributes: Vec::new(),
        children: vec![HtmlDocumentNode::Element {
            node_id: 12,
            tag: "span".to_string(),
            attributes: Vec::new(),
            children: Vec::new(),
        }],
    };
    assert_eq!(
        TableIntrinsic::min_content_width(&node, &CssStyle::browser_default()),
        0.0
    );
}

#[test]
fn parsed_table_cell_uses_no_wrap_element_intrinsic_width() -> Result<(), String> {
    let document = HtmlDocument::parse(
        "<table><caption>caption prefix</caption><tr><td>unrelated cell</td><td id=target style=\"white-space:nowrap\">prefix <strong>important phrase</strong> suffix</td></tr></table>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let target_width = projected_target_cell_width(&nodes)?;
    let control = HtmlDocument::parse(
        "<table><tr><td id=target style=\"white-space:nowrap\">prefix <strong>important phrase</strong> suffix</td></tr></table>",
    );
    let control_nodes = control.interactive_nodes_with_styles(&HashMap::new());
    let control_width = projected_target_cell_width(&control_nodes)?;
    assert!(target_width > 0.0);
    assert_eq!(target_width, control_width);
    Ok(())
}

pub(super) fn projected_target_cell_width(nodes: &[HtmlDocumentNode]) -> Result<f32, String> {
    let (cell, style) = nodes
        .iter()
        .find_map(find_target_cell)
        .ok_or_else(|| "parsed table cell must be projected".to_string())?;
    if style.white_space != super::CssWhiteSpace::NoWrap {
        return Err("target cell must retain nowrap style".to_string());
    }
    Ok(TableIntrinsic::min_content_width(cell, &style))
}

fn find_target_cell(node: &HtmlDocumentNode) -> Option<(&HtmlDocumentNode, CssStyle)> {
    match node {
        HtmlDocumentNode::Element {
            tag,
            attributes,
            children,
            ..
        } => {
            if tag == "td"
                && attributes
                    .iter()
                    .any(|(name, value)| name == "id" && value == "target")
            {
                return Some((
                    node,
                    CssStyle::from_element(tag, attributes, &CssStyle::browser_default()),
                ));
            }
            children.iter().find_map(find_target_cell)
        }
        HtmlDocumentNode::Text(_) => None,
    }
}

#[path = "layout_table_intrinsic_inline_children_tests.rs"]
mod inline_children;
