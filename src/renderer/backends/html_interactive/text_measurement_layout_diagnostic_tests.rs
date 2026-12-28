use super::super::super::style::CssStyle;
use super::super::{
    TextMeasurementDiagnosticScope, TextMeasurementDiagnosticStats, start_style_timing,
    start_taffy_timing,
};
use crate::renderer::backends::html_browser::HtmlBrowserViewport;
use crate::renderer::backends::html_document::{HtmlDocument, HtmlDocumentNode};
use crate::renderer::backends::html_interactive::layout::HtmlLayoutRenderer;
use std::collections::HashMap;
use std::panic::AssertUnwindSafe;

const TEST_VIEWPORT_WIDTH: u32 = 160;
const TEST_VIEWPORT_HEIGHT: u32 = 80;
const NATURAL_LAYOUT_WIDTH: u32 = 120;
const NATURAL_LAYOUT_HEIGHT: u32 = 160;
const NO_SCROLL_Y: f32 = 0.0;
const DEVICE_SCALE: f32 = 1.0;
const ZERO_LENGTH: f32 = 0.0;

#[path = "text_measurement_column_alignment_tests.rs"]
mod column_alignment;

fn real_flex_nodes() -> Vec<HtmlDocumentNode> {
    let child = HtmlDocumentNode::Element {
        node_id: 2,
        tag: "div".to_string(),
        attributes: vec![("style".to_string(), "width:24px;height:12px".to_string())],
        children: Vec::new(),
    };
    vec![HtmlDocumentNode::Element {
        node_id: 1,
        tag: "div".to_string(),
        attributes: vec![(
            "style".to_string(),
            "display:flex;width:120px;height:40px".to_string(),
        )],
        children: vec![child],
    }]
}

fn find_element_id(nodes: &[HtmlDocumentNode], id: &str) -> Option<u64> {
    nodes.iter().find_map(|node| match node {
        HtmlDocumentNode::Element {
            node_id,
            attributes,
            children,
            ..
        } => {
            if attributes
                .iter()
                .any(|(name, value)| name == "id" && value == id)
            {
                Some(*node_id)
            } else {
                find_element_id(children, id)
            }
        }
        HtmlDocumentNode::Text(_) => None,
    })
}

fn parsed_nodes(html: &str) -> Vec<HtmlDocumentNode> {
    HtmlDocument::parse(html).interactive_nodes_with_styles(&HashMap::new())
}

#[test]
fn parsed_column_reverse_nonstretch_keeps_intrinsic_cross_size() -> Result<(), String> {
    let html = "<style>html,body{margin:0}</style><div id=reverse style='display:flex;flex-direction:column-reverse;align-items:center;width:120px'><span id=child style='white-space:nowrap'>small</span></div>";
    let nodes = parsed_nodes(html);
    let reverse_id = find_element_id(&nodes, "reverse").ok_or("reverse element missing")?;
    let child_id = find_element_id(&nodes, "child").ok_or("child element missing")?;
    let viewport = HtmlBrowserViewport {
        width: NATURAL_LAYOUT_WIDTH,
        height: NATURAL_LAYOUT_HEIGHT,
        device_scale_factor: DEVICE_SCALE,
    };
    let rendered =
        HtmlLayoutRenderer::render(&nodes, viewport, NO_SCROLL_Y, &HashMap::new(), None)?;
    let reverse = rendered
        .element_boxes
        .iter()
        .find(|element| element.node_id == reverse_id)
        .ok_or("reverse box missing")?;
    let child = rendered
        .element_boxes
        .iter()
        .find(|element| element.node_id == child_id)
        .ok_or("child box missing")?;
    assert_eq!(reverse.width, NATURAL_LAYOUT_WIDTH as f32);
    assert!(child.width > ZERO_LENGTH && child.width < reverse.width);
    Ok(())
}

#[test]
fn parsed_sparse_table_renders_all_cells() -> Result<(), String> {
    let html = "<style>html,body{margin:0}</style><table id=table style='width:120px'><tbody><tr><td id=first style='background:#112233'>one</td></tr><tr><td id=second style='width:40px;background:#223344'>two</td><td id=third style='background:#334455'>longer content</td></tr></tbody></table>";
    let nodes = parsed_nodes(html);
    let table_id = find_element_id(&nodes, "table").ok_or("table element missing")?;
    let viewport = HtmlBrowserViewport {
        width: NATURAL_LAYOUT_WIDTH,
        height: NATURAL_LAYOUT_HEIGHT,
        device_scale_factor: DEVICE_SCALE,
    };
    let rendered =
        HtmlLayoutRenderer::render(&nodes, viewport, NO_SCROLL_Y, &HashMap::new(), None)?;
    let table = rendered
        .element_boxes
        .iter()
        .find(|element| element.node_id == table_id)
        .ok_or("table box missing")?;
    assert_eq!(table.width, NATURAL_LAYOUT_WIDTH as f32);
    assert!(rendered.svg.contains("fill=\"#112233\""));
    assert!(rendered.svg.contains("fill=\"#223344\""));
    assert!(rendered.svg.contains("fill=\"#334455\""));
    assert!(rendered.svg.contains("one"));
    assert!(rendered.svg.contains("two"));
    assert!(rendered.svg.contains("longer"));
    assert!(rendered.svg.contains("content"));
    Ok(())
}

#[path = "text_measurement_layout_diagnostic_real_style_tests.rs"]
mod real_style;
