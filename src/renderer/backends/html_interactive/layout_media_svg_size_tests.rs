const ATTRIBUTE_COUNT: usize = 3;

use super::super::super::layout::HtmlLayoutRenderer;
use super::super::super::style::CssStyle;
use super::super::test_support::{TestResult, find_svg, svg_coordinate};
use super::{embedded_svg_size, quantize_css_layout};
use crate::HtmlBrowserViewport;
use crate::renderer::backends::html_document::HtmlDocument;
use std::collections::HashMap;
use xmltree::Element;

const FRACTIONAL_VIEW_BOX_WIDTH: f32 = 235.179_69;
const FRACTIONAL_VIEW_BOX_HEIGHT: f32 = 367.0;
const FRACTIONAL_USED_WIDTH: f32 = 235.171_88;
const FRACTIONAL_USED_HEIGHT: f32 = 366.984_38;
const FRACTIONAL_AVAILABLE_WIDTH: f32 = 400.0;
const JOURNEY_HOST_WIDTH: f32 = 924.0;
const JOURNEY_HOST_HEIGHT: f32 = 540.0;
const JOURNEY_SVG_WIDTH_VALUE: f32 = 900.0;
const JOURNEY_MIN_HEIGHT: f32 = 600.0;
const JOURNEY_CAPTURE_WIDTH: u32 = 924;
const JOURNEY_CAPTURE_HEIGHT: u32 = 564;
const JOURNEY_CENTERED_OFFSET: f32 = 12.0;
const JOURNEY_SVG_WIDTH: &str = "900";
const JOURNEY_SVG_HEIGHT: &str = "565";
const JOURNEY_VIEW_BOX: &str = "0 -25 900 540";

#[test]
fn svg_dimensions_follow_css_layout_unit_floor() {
    let style = CssStyle::browser_default();
    let attributes = [(
        "viewbox".to_owned(),
        format!("0 0 {FRACTIONAL_VIEW_BOX_WIDTH} {FRACTIONAL_VIEW_BOX_HEIGHT}"),
    )];
    assert_eq!(
        quantize_css_layout(FRACTIONAL_VIEW_BOX_WIDTH),
        FRACTIONAL_USED_WIDTH
    );
    assert_eq!(
        embedded_svg_size(&attributes, FRACTIONAL_AVAILABLE_WIDTH, &style),
        (FRACTIONAL_USED_WIDTH, FRACTIONAL_USED_HEIGHT)
    );
}

#[test]
fn svg_max_height_uses_the_containing_block_without_scaling_width() {
    let mut parent = CssStyle::browser_default();
    parent.percentage_height_basis = Some(JOURNEY_HOST_HEIGHT);
    let style = CssStyle::from_attributes(
        &[("style".to_owned(), "max-height:100%".to_owned())],
        &parent,
    );
    let attributes = journey_svg_attributes();

    assert_eq!(
        embedded_svg_size(&attributes, JOURNEY_HOST_WIDTH, &style),
        (JOURNEY_SVG_WIDTH_VALUE, JOURNEY_HOST_HEIGHT)
    );
}

#[test]
fn svg_min_height_wins_when_max_height_is_smaller() {
    let style = CssStyle::from_attributes(
        &[(
            "style".to_owned(),
            format!("min-height:{JOURNEY_MIN_HEIGHT}px;max-height:{JOURNEY_HOST_HEIGHT}px"),
        )],
        &CssStyle::browser_default(),
    );
    let attributes = journey_svg_attributes();

    assert_eq!(
        embedded_svg_size(&attributes, JOURNEY_HOST_WIDTH, &style),
        (JOURNEY_SVG_WIDTH_VALUE, JOURNEY_MIN_HEIGHT)
    );
}

#[test]
fn svg_max_height_keeps_centered_parent_origin() -> TestResult {
    let svg = rendered_journey_svg()?;
    for (name, expected) in [
        ("x", JOURNEY_CENTERED_OFFSET),
        ("y", JOURNEY_CENTERED_OFFSET),
        ("width", JOURNEY_SVG_WIDTH_VALUE),
        ("height", JOURNEY_HOST_HEIGHT),
    ] {
        let actual = svg_coordinate(&svg, name)?;
        assert_eq!(actual, expected, "SVG {name}={actual}, expected {expected}");
    }
    Ok(())
}

fn journey_svg_attributes() -> [(String, String); ATTRIBUTE_COUNT] {
    [
        ("width".to_owned(), JOURNEY_SVG_WIDTH.to_owned()),
        ("height".to_owned(), JOURNEY_SVG_HEIGHT.to_owned()),
        ("viewbox".to_owned(), JOURNEY_VIEW_BOX.to_owned()),
    ]
}

fn rendered_journey_svg() -> TestResult<Element> {
    let html = format!(
        "<style>html,body{{margin:0}}</style><main style=\"width:{JOURNEY_CAPTURE_WIDTH}px;height:{JOURNEY_CAPTURE_HEIGHT}px;display:flex;align-items:center;justify-content:center\"><div style=\"width:{JOURNEY_HOST_WIDTH}px;height:{JOURNEY_HOST_HEIGHT}px;display:flex;align-items:center;justify-content:center\"><svg width=\"{JOURNEY_SVG_WIDTH}\" height=\"{JOURNEY_SVG_HEIGHT}\" viewBox=\"{JOURNEY_VIEW_BOX}\" style=\"max-width:{JOURNEY_SVG_WIDTH}px;max-height:100%\"></svg></div></main>"
    );
    let document = HtmlDocument::parse(&html);
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let viewport = HtmlBrowserViewport::new(JOURNEY_CAPTURE_WIDTH, JOURNEY_CAPTURE_HEIGHT, 1.0)?;
    let layout = HtmlLayoutRenderer::render(&nodes, viewport, 0.0, &HashMap::new(), None)?;
    let root = Element::parse(layout.svg.as_bytes())?;
    Ok(find_svg(&root).ok_or("missing journey SVG")?.clone())
}
