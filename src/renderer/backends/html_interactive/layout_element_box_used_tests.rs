const PARENT_NODE: u64 = 71;
const INLINE_WIDTH: f32 = 12.0;
const ANCHOR_Y: f32 = 40.0;
const ANCHOR_WIDTH: f32 = 200.0;
const CHILD_NODE: u64 = 72;
const VIEWPORT_WIDTH: u32 = 320;
const VIEWPORT_HEIGHT: u32 = 240;

use super::*;

#[test]
fn styled_element_records_click_targets_and_anchors() {
    let mut renderer = test_renderer();
    let index = record_interactive_metadata(&mut renderer);

    assert_eq!(renderer.anchor_positions.get("section-link"), Some(&12.0));
    assert_eq!(renderer.hit_targets[index].node_id, 9);
    assert_eq!(renderer.hit_targets[index].y, 12.0);
    assert_eq!(renderer.hit_targets[index].height, 24.0);
}

#[test]
fn used_border_box_drives_paint_element_box_and_hit_target() {
    let mut renderer = test_renderer();
    let (used, bottom) = render_used_border_box(&mut renderer, "div");
    let mut normal_renderer = test_renderer();
    render_normal_child(&mut normal_renderer, "div");

    assert_used_border_box_output(&renderer, used);
    assert_eq!(
        element_box_geometry(&renderer, 72),
        element_box_geometry(&normal_renderer, 72)
    );
    assert_eq!(bottom, 160.0);
}

#[test]
fn used_border_box_preserves_inline_child_geometry() {
    let mut used_renderer = test_renderer();
    render_used_border_box(&mut used_renderer, "span");
    let mut normal_renderer = test_renderer();
    render_normal_child(&mut normal_renderer, "span");

    assert_eq!(
        element_box_geometry(&used_renderer, 72),
        element_box_geometry(&normal_renderer, 72)
    );
}

fn render_used_border_box(
    renderer: &mut HtmlLayoutRenderer,
    child_tag: &str,
) -> (UsedBorderBox, f32) {
    let attributes = vec![
        ("id".to_string(), "used-box".to_string()),
        ("onclick".to_string(), "activate()".to_string()),
        (
            "style".to_string(),
            "width:12px;padding:10%;margin-bottom:10%;background:#1e293b".to_string(),
        ),
    ];
    let children = [used_border_box_child(child_tag)];
    let element = ElementRenderContext {
        node_id: PARENT_NODE,
        tag: "div",
        attributes: &attributes,
        children: &children,
    };
    let style = CssStyle::from_element("div", &attributes, &CssStyle::browser_default());
    let used = used_border_box();
    let bottom = renderer.render_styled_element(
        element,
        LayoutContext::new(0.0, 0.0, INLINE_WIDTH, &style, DetailsContext::NONE)
            .with_used_border_box(&used),
    );
    (used, bottom)
}

fn render_normal_child(renderer: &mut HtmlLayoutRenderer, child_tag: &str) {
    let attributes = vec![(
        "style".to_string(),
        "width:160px;height:60px;padding:20px".to_string(),
    )];
    let children = [used_border_box_child(child_tag)];
    let element = ElementRenderContext {
        node_id: PARENT_NODE,
        tag: "div",
        attributes: &attributes,
        children: &children,
    };
    let style = CssStyle::from_element("div", &attributes, &CssStyle::browser_default());
    renderer.render_styled_element(
        element,
        LayoutContext::new(100.0, ANCHOR_Y, ANCHOR_WIDTH, &style, DetailsContext::NONE),
    );
}

fn used_border_box_child(tag: &str) -> HtmlDocumentNode {
    HtmlDocumentNode::Element {
        node_id: CHILD_NODE,
        tag: tag.to_string(),
        attributes: vec![("style".to_string(), "width:7px;height:5px".to_string())],
        children: Vec::new(),
    }
}

fn element_box_geometry(
    renderer: &HtmlLayoutRenderer,
    node_id: u64,
) -> Option<(f32, f32, f32, f32)> {
    renderer
        .element_boxes
        .iter()
        .find(|box_| box_.node_id == node_id)
        .map(|box_| (box_.x, box_.y, box_.width, box_.height))
}

fn assert_used_border_box_output(renderer: &HtmlLayoutRenderer, used: UsedBorderBox) {
    assert_eq!(renderer.anchor_positions.get("used-box"), Some(&used.y));
    assert!(renderer.element_boxes.iter().any(|box_| {
        box_.node_id == 71
            && (box_.x, box_.y, box_.width, box_.height)
                == (used.x, used.y, used.width, used.height)
    }));
    assert!(renderer.hit_targets.iter().any(|target| {
        target.node_id == 71
            && (target.x, target.y, target.width, target.height)
                == (used.x, used.y, used.width, used.height)
    }));
    assert_eq!(
        element_box_geometry(renderer, 72),
        Some((120.0, 60.0, 7.0, 5.0))
    );
    assert!(
        renderer
            .svg
            .contains(r#"x="100" y="40" width="200" height="100""#)
    );
}

pub(super) fn test_renderer() -> HtmlLayoutRenderer {
    HtmlLayoutRenderer::new(
        HtmlBrowserViewport {
            width: VIEWPORT_WIDTH,
            height: VIEWPORT_HEIGHT,
            device_scale_factor: 1.0,
        },
        0.0,
        &HashMap::new(),
        None,
    )
}
