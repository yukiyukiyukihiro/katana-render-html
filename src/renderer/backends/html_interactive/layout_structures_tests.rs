use crate::renderer::backends::html_interactive::parse_layout_value;
const VIEWPORT_WIDTH: u32 = 320;
const VIEWPORT_HEIGHT: u32 = 240;

use super::HtmlLayoutRenderer;
use crate::renderer::backends::html_browser::HtmlBrowserViewport;
use crate::renderer::backends::html_document::HtmlDocumentNode;
use crate::renderer::backends::html_interactive::style::CssStyle;
use std::collections::HashMap;

#[test]
fn list_flow_errors_are_recorded_at_the_item_start() {
    use super::accept_list_flow_result;

    let mut layout_error = None;

    let bottom = accept_list_flow_result(&mut layout_error, Err("layout failed".into()), 12.0);

    assert_eq!(bottom, 12.0);
    assert_eq!(layout_error.as_deref(), Some("layout failed"));
}

fn list_item(node_id: u64) -> HtmlDocumentNode {
    HtmlDocumentNode::Element {
        node_id,
        tag: "li".to_string(),
        attributes: Vec::new(),
        children: vec![HtmlDocumentNode::Text("item".to_string())],
    }
}

fn viewport() -> HtmlBrowserViewport {
    HtmlBrowserViewport {
        width: VIEWPORT_WIDTH,
        height: VIEWPORT_HEIGHT,
        device_scale_factor: 1.0,
    }
}

#[test]
fn list_markers_are_skipped_when_list_style_is_none() {
    let mut style = CssStyle::browser_default();
    style.list_style_none = true;
    let mut renderer = HtmlLayoutRenderer::new(viewport(), 0.0, &HashMap::new(), None);

    let nodes = [list_item(1)];
    renderer.render_list(&nodes, 0.0, 0.0, 160.0, &style, false);

    assert!(!renderer.svg.contains("•"));
}

#[cfg(target_os = "macos")]
#[test]
fn list_items_resolve_normal_height_for_their_actual_fonts() {
    let mut style = CssStyle::browser_default();
    style.font_family = "-apple-system, Hiragino Sans, sans-serif".to_string();
    let nodes = [HtmlDocumentNode::Element {
        node_id: 1,
        tag: "li".to_string(),
        attributes: Vec::new(),
        children: vec![HtmlDocumentNode::Text("日本語".to_string())],
    }];
    let mut renderer = HtmlLayoutRenderer::new(viewport(), 0.0, &HashMap::new(), None);
    let bottom = renderer.render_list(&nodes, 0.0, 0.0, 160.0, &style, true);
    assert_eq!(bottom, 24.0);
}

#[test]
fn marker_width_is_zero_when_list_style_is_none() {
    let mut style = CssStyle::browser_default();
    style.list_style_none = true;
    let mut renderer = HtmlLayoutRenderer::new(viewport(), 0.0, &HashMap::new(), None);
    let svg_length = renderer.svg.len();

    assert_eq!(renderer.list_marker_width(None, 0.0, 0.0, &style, &[]), 0.0);
    assert_eq!(renderer.svg.len(), svg_length);
}

#[test]
fn marker_width_reserves_space_without_painting_when_marker_is_absent() {
    let style = CssStyle::browser_default();
    let mut renderer = HtmlLayoutRenderer::new(viewport(), 0.0, &HashMap::new(), None);
    let svg_length = renderer.svg.len();

    assert_eq!(
        renderer.list_marker_width(None, 0.0, 0.0, &style, &[]),
        super::LIST_MARKER_WIDTH
    );
    assert_eq!(renderer.svg.len(), svg_length);
}

#[test]
fn list_markers_are_painted_when_enabled() {
    let mut style = CssStyle::browser_default();
    style.list_style_none = false;
    let mut renderer = HtmlLayoutRenderer::new(viewport(), 0.0, &HashMap::new(), None);

    let nodes = [list_item(1)];
    renderer.render_list(&nodes, 0.0, 0.0, 160.0, &style, false);
    assert!(renderer.svg.contains(">•<"));
    assert!(renderer.svg.contains(">item<"));
}

#[test]
fn decimal_marker_uses_the_same_baseline_as_cjk_item_text() -> Result<(), String> {
    let style = CssStyle::browser_default();
    let mut renderer = HtmlLayoutRenderer::new(viewport(), 0.0, &HashMap::new(), None);
    let node = HtmlDocumentNode::Element {
        node_id: 1,
        tag: "li".to_string(),
        attributes: Vec::new(),
        children: vec![HtmlDocumentNode::Text("検索条件".to_string())],
    };
    renderer.render_list(&[node], 0.0, 0.0, 160.0, &style, true);
    let svg = format!("{}</svg>", renderer.svg);
    let document = crate::TestVerdict::must(
        resvg::usvg::roxmltree::Document::parse(&svg),
        "rendered marker SVG parses",
    );
    let mut items = document
        .descendants()
        .filter(|node| node.has_tag_name("text"));
    let marker = items.next().ok_or("missing decimal marker")?;
    let text = items.next().ok_or("missing item text")?;
    assert_eq!(marker.text(), Some("1."));
    assert_eq!(text.text(), Some("検索条件"));
    assert_eq!(marker.attribute("y"), text.attribute("y"));
    Ok(())
}

#[test]
fn outside_marker_advances_and_gap_align_for_digit_counts_and_bullets() {
    let style = CssStyle::browser_default();
    let mut renderer = HtmlLayoutRenderer::new(viewport(), 0.0, &HashMap::new(), None);
    let gutter_x = 40.0;
    let marker_gap = super::super::text_metrics::text_width(" ", &style);

    for (ordered, index, marker) in [
        (true, 9, "9."),
        (true, 10, "10."),
        (true, 100, "100."),
        (false, 1, "•"),
    ] {
        let marker_advance = super::super::text_metrics::text_width(marker, &style);
        let expected_x = gutter_x + super::LIST_MARKER_WIDTH - marker_gap - marker_advance;
        let start = renderer.svg.len();

        renderer.paint_list_marker(ordered, index, gutter_x, 0.0, &style);

        let painted = &renderer.svg[start..];
        assert!(painted.contains(&format!(">{marker}</text>")), "{painted}");
        assert!(
            painted_text_x(painted).is_some_and(|actual_x| (actual_x - expected_x).abs() < 0.001),
            "{painted}"
        );
    }
}

#[test]
fn invalid_marker_coordinates_are_not_parsed() {
    assert_eq!(painted_text_x("<text x=\"not-a-number\">"), None);
    assert_eq!(painted_text_x("<text>"), None);
}

fn painted_text_x(svg: &str) -> Option<f32> {
    parse_layout_value(svg.split_once("<text x=\"")?.1.split_once('"')?.0)
}
