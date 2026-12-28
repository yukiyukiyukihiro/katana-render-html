const ANCHOR_Y: f32 = 40.0;
const ANCHOR_WIDTH: f32 = 200.0;
const CONTENT_X: f32 = 120.0;
const CONTENT_HEIGHT: f32 = 60.0;
const CONTENT_WIDTH: f32 = 160.0;
const BOTTOM_MARGIN: f32 = 20.0;
const VIEWPORT_WIDTH: u32 = 320;
const VIEWPORT_HEIGHT: u32 = 240;
const CONTENT_Y: f32 = 60.0;

use super::*;

#[test]
fn ancestor_rotation_updates_descendant_element_boxes() {
    assert_eq!(
        render_rotated_ancestor()
            .as_ref()
            .map(descendant_axis_aligned),
        Ok(Some((60.0, -30.0, 10.0, 20.0)))
    );
}

pub(super) fn used_border_box() -> UsedBorderBox {
    UsedBorderBox {
        x: 100.0,
        y: ANCHOR_Y,
        width: ANCHOR_WIDTH,
        height: 100.0,
        padding_x: 100.0,
        padding_y: ANCHOR_Y,
        padding_width: ANCHOR_WIDTH,
        padding_height: 100.0,
        content_x: CONTENT_X,
        content_y: CONTENT_Y,
        content_width: CONTENT_WIDTH,
        content_height: CONTENT_HEIGHT,
        margin_bottom: BOTTOM_MARGIN,
    }
}

#[test]
fn half_turn_rotation_removes_sine_noise() {
    let mut element_box = test_element_box();
    element_box.rotate_about(HALF_TURN_DEGREES, TEST_BOX_CENTER_X, TEST_BOX_CENTER_Y);
    assert_eq!(
        element_box.transformed_corners,
        [
            (TEST_BOX_WIDTH, TEST_BOX_HEIGHT),
            (0.0, TEST_BOX_HEIGHT),
            (0.0, 0.0),
            (TEST_BOX_WIDTH, 0.0),
        ]
    );
}

fn test_box_padding_edge() -> super::super::super::types::OverflowClip {
    super::super::super::types::OverflowClip::new(
        1,
        0.0,
        0.0,
        TEST_BOX_WIDTH,
        TEST_BOX_HEIGHT,
        0.0,
        0.0,
    )
}

fn test_element_box() -> ElementBox {
    ElementBox {
        node_id: 1,
        x: 0.0,
        y: 0.0,
        width: TEST_BOX_WIDTH,
        height: TEST_BOX_HEIGHT,
        transformed_corners: ElementBox::rectangle_corners(
            0.0,
            0.0,
            TEST_BOX_WIDTH,
            TEST_BOX_HEIGHT,
        ),
        positioning_context: ElementPositioningContext::InFlow,
        positioning_origin_node_id: None,
        participates_in_flow: true,
        ancestor_node_ids: Vec::new(),
        overflow_clips: Vec::new(),
        overflow_clip_axes: (false, false),
        padding_edge: test_box_padding_edge(),
        inline_fragments: Vec::new(),
        static_flow_offset: (0.0, 0.0),
    }
}

fn render_rotated_ancestor() -> Result<LayoutResult, String> {
    HtmlLayoutRenderer::render(
        &rotated_ancestor_nodes(),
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

fn rotated_ancestor_nodes() -> Vec<HtmlDocumentNode> {
    vec![HtmlDocumentNode::Element {
        node_id: 1,
        tag: "div".to_string(),
        attributes: vec![(
            "style".to_string(),
            "width: 100px; height: 40px; transform: rotate(90deg)".to_string(),
        )],
        children: vec![HtmlDocumentNode::Element {
            node_id: 2,
            tag: "div".to_string(),
            attributes: vec![("style".to_string(), "width: 20px; height: 10px".to_string())],
            children: Vec::new(),
        }],
    }]
}

fn descendant_axis_aligned(layout: &LayoutResult) -> Option<(f32, f32, f32, f32)> {
    layout
        .element_boxes
        .iter()
        .find(|element| element.node_id == 2)
        .map(|target| target.transformed_axis_aligned())
}
