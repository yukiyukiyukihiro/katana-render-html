use crate::renderer::backends::html_browser::HtmlBrowserViewport;
use crate::renderer::backends::html_document::HtmlDocument;
use crate::renderer::backends::html_interactive::{
    layout::HtmlLayoutRenderer, types::LayoutResult,
};
use std::collections::HashMap;

const ANCHOR_VIEWPORT_WIDTH: u32 = 320;
const ANCHOR_VIEWPORT_HEIGHT: u32 = 240;
const ANCHOR_VIEWPORT_SCALE: f32 = 1.0;
const ANCHOR_SCROLL_Y: f32 = 0.0;

#[test]
fn hidden_styled_elements_and_unknown_leaves_do_not_create_geometry() {
    let viewport = HtmlBrowserViewport {
        width: ANCHOR_VIEWPORT_WIDTH,
        height: ANCHOR_VIEWPORT_HEIGHT,
        device_scale_factor: ANCHOR_VIEWPORT_SCALE,
    };
    let mut renderer = HtmlLayoutRenderer::new(viewport, 0.0, &HashMap::new(), None);
    let previous_svg = renderer.svg.clone();
    let mut style = crate::renderer::backends::html_interactive::style::CssStyle::browser_default();
    style.apply("display", "none");
    let element = super::ElementRenderContext {
        node_id: 1,
        tag: "div",
        attributes: &[],
        children: &[],
    };
    let layout = super::LayoutContext::new(0.0, 25.0, 100.0, &style, super::DetailsContext::NONE);
    assert_eq!(
        super::render_styled_element(&mut renderer, element, layout),
        25.0
    );
    renderer.record_leaf_box_geometry(1, 0.0, 25.0, 100.0, 15.0);
    assert!(renderer.element_boxes.is_empty());
    assert_eq!(renderer.svg, previous_svg);
}
#[test]
fn anchors_match_signed_margin_boxes_and_preserve_first_duplicate_owner() -> Result<(), String> {
    let (layout, positive_id, negative_id, duplicate_id) = render_margin_fixture()?;
    let positive = element_box(&layout, positive_id)?;
    let negative = element_box(&layout, negative_id)?;
    let duplicate = element_box(&layout, duplicate_id)?;
    assert_eq!(layout.anchor_positions.get("positive"), Some(&positive.y));
    assert_eq!(layout.anchor_positions.get("negative"), Some(&negative.y));
    assert_eq!(layout.anchor_positions.get("duplicate"), Some(&duplicate.y));
    assert!(positive.y > 0.0, "positive margin did not move the box");
    assert!(
        negative.y < positive.y + positive.height,
        "negative margin did not reduce the block gap"
    );
    Ok(())
}

#[test]
fn missing_and_hidden_elements_fail_bounds_lookup() -> Result<(), String> {
    let html =
        "<main><div id=visible>shown</div><div id=hidden style='display:none'>hidden</div></main>";
    let mut document = HtmlDocument::parse(html);
    let visible = required_element_id(&mut document, "visible")?;
    let hidden = required_element_id(&mut document, "hidden")?;
    let layout = render_document(&document)?;
    assert!(element_box(&layout, visible).is_ok());
    assert_eq!(
        required_element_id(&mut document, "missing")
            .err()
            .as_deref(),
        Some("missing element missing")
    );
    assert_eq!(
        element_box(&layout, hidden).err().as_deref(),
        Some(format!("missing element box for node {hidden}").as_str())
    );
    Ok(())
}

fn render_margin_fixture() -> Result<(LayoutResult, u64, u64, u64), String> {
    let html = "<style>html,body{margin:0}</style><main style='margin:0'><div id=positive style='margin-top:17px'>Positive</div><div id=negative style='margin-top:-7px'>Negative</div><div id=duplicate style='margin-top:11px;padding-top:1px'><div id=duplicate style='margin-top:13px'>Nested</div></div></main>";
    let mut document = HtmlDocument::parse(html);
    let positive_id = required_element_id(&mut document, "positive")?;
    let negative_id = required_element_id(&mut document, "negative")?;
    let duplicate_id = required_element_id(&mut document, "duplicate")?;
    let layout = render_document(&document)?;
    Ok((layout, positive_id, negative_id, duplicate_id))
}

fn render_document(document: &HtmlDocument) -> Result<LayoutResult, String> {
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let viewport = HtmlBrowserViewport {
        width: ANCHOR_VIEWPORT_WIDTH,
        height: ANCHOR_VIEWPORT_HEIGHT,
        device_scale_factor: ANCHOR_VIEWPORT_SCALE,
    };
    HtmlLayoutRenderer::render(&nodes, viewport, ANCHOR_SCROLL_Y, &HashMap::new(), None)
}

fn required_element_id(document: &mut HtmlDocument, id: &str) -> Result<u64, String> {
    document
        .get_element_by_id(id)
        .ok_or_else(|| format!("missing element {id}"))
}

fn element_box(
    layout: &LayoutResult,
    node_id: u64,
) -> Result<&crate::renderer::backends::html_interactive::types::ElementBox, String> {
    layout
        .element_boxes
        .iter()
        .find(|element_box| element_box.node_id == node_id)
        .ok_or_else(|| format!("missing element box for node {node_id}"))
}
