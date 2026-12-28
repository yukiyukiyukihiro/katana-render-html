use super::super::super::line_plan::InlineLinePlan;
use crate::renderer::backends::html_browser::HtmlBrowserViewport;
use crate::renderer::backends::html_document::{HtmlDocument, HtmlDocumentNode};
use crate::renderer::backends::html_interactive::{
    layout::HtmlLayoutRenderer, style::CssStyle, types::DetailsContext,
};
use std::collections::{HashMap, HashSet};

#[test]
fn pending_space_transitions_preserve_lazy_measurement_and_consumption() {
    let mut pending = None;
    let mut calls = 0;
    super::remember_pending_space(&mut pending, false, || {
        calls += 1;
        3.0
    });
    assert_eq!((pending, calls), (None, 0));
    super::remember_pending_space(&mut pending, true, || {
        calls += 1;
        3.0
    });
    assert_eq!((pending, calls), (Some(3.0), 1));
    assert_eq!(super::take_pending_space(&mut pending), Some(3.0));
    assert!(pending.is_none());
}

const VIEWPORT_WIDTH: u32 = 400;
const VIEWPORT_HEIGHT: u32 = 200;

fn paint_text(text: &str) -> (String, f32, f32) {
    let viewport = HtmlBrowserViewport {
        width: VIEWPORT_WIDTH,
        height: VIEWPORT_HEIGHT,
        device_scale_factor: 1.0,
    };
    let mut renderer = HtmlLayoutRenderer::new(viewport, 0.0, &HashMap::new(), None);
    let style = CssStyle::browser_default();
    let bottom = renderer.render_nodes(
        &[HtmlDocumentNode::Text(text.to_string())],
        0.0,
        0.0,
        VIEWPORT_WIDTH as f32,
        &style,
        DetailsContext::NONE,
    );
    (renderer.svg, bottom, style.line_height)
}

#[test]
fn source_indentation_and_tabs_do_not_create_visible_line_breaks() {
    let (svg, bottom, line_height) = paint_text("\n  First\t second\n  ");
    assert_eq!(bottom, line_height);
    assert!(svg.contains(">First second</text>"), "{svg}");
    assert_eq!(svg.matches("<text ").count(), 1);
}

#[test]
fn nonbreaking_spaces_remain_in_the_rendered_text() {
    let (svg, bottom, line_height) = paint_text("A\u{a0}B\u{a0}");
    assert_eq!(bottom, line_height);
    assert!(svg.contains(">A\u{a0}B\u{a0}</text>"), "{svg}");
}

#[test]
fn collapsible_whitespace_alone_does_not_create_a_text_box() {
    let (svg, bottom, _) = paint_text("\n\t \r");
    assert_eq!(bottom, 0.0);
    assert!(!svg.contains("<text "), "{svg}");
}

#[test]
fn parsed_mixed_font_whitespace_uses_preceding_text_owner_for_geometry() -> Result<(), String> {
    let html = "<div class=probe style=\"font-family:Helvetica Neue;font-size:14px;line-height:24px\">履歴表の <code style=\"font-family:Menlo\">&lt;tbody&gt;</code></div>";
    let (style, children) = probe_parts(html)?;
    let code = children
        .iter()
        .find(|node| matches!(node, HtmlDocumentNode::Element { tag, .. } if tag == "code"))
        .ok_or("code projection missing")?;
    let code_id = match code {
        HtmlDocumentNode::Element { node_id, .. } => *node_id,
        HtmlDocumentNode::Text(_) => return Err("code projection was text".to_string()),
    };
    let (renderer, _) = render_probe(&children, &style, VIEWPORT_WIDTH as f32);
    let code_box = renderer
        .element_boxes
        .iter()
        .find(|element| element.node_id == code_id)
        .ok_or("code box missing")?;
    let expected = super::super::super::InlineMeasurement::text_width("履歴表の", &style)
        + super::super::super::InlineMeasurement::text_width(" ", &style);
    assert!(
        (code_box.x - expected).abs() <= 1.0 / 64.0,
        "code_x={}, expected={expected}",
        code_box.x
    );
    Ok(())
}

#[cfg(target_os = "macos")]
#[path = "layout_inline_whitespace_han_tests.rs"]
mod han_tests;

#[path = "layout_inline_whitespace_parsed_probe_tests.rs"]
mod parsed_probe;
use parsed_probe::{probe_parts, render_probe};
use parsed_probe::{svg_attribute, svg_text_element};
