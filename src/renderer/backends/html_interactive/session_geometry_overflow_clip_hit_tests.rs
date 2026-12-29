use super::{hit_owner_is_visible, visible_through_overflow_clips};
use crate::renderer::backends::html_interactive::types::{
    ElementBox, ElementPositioningContext, OverflowClip,
};

fn element_with_clip(clip: Option<OverflowClip>) -> ElementBox {
    let x = 0.0;
    let y = 0.0;
    let width = 100.0;
    let height = 100.0;
    ElementBox {
        node_id: 1,
        x,
        y,
        width,
        height,
        transformed_corners: ElementBox::rectangle_corners(x, y, width, height),
        positioning_context: ElementPositioningContext::InFlow,
        positioning_origin_node_id: None,
        participates_in_flow: true,
        ancestor_node_ids: Vec::new(),
        overflow_clips: clip.into_iter().collect(),
        overflow_clip_axes: (true, true),
        padding_edge: OverflowClip::new(1, x, y, width, height, 0.0, 0.0),
        inline_fragments: Vec::new(),
        static_flow_offset: (0.0, 0.0),
    }
}

#[test]
fn no_clip_keeps_hit_inside_element() {
    let element = element_with_clip(None);
    assert!(visible_through_overflow_clips(&element, 90.0, 90.0));
}

#[test]
fn hit_target_without_owner_element_is_rejected() {
    let elements = [element_with_clip(None)];
    assert!(hit_owner_is_visible(&elements, 1, 20.0, 20.0));
    assert!(!hit_owner_is_visible(&elements, 2, 20.0, 20.0));
}

#[test]
fn inactive_axes_do_not_reject_point_outside_clip_bounds() {
    let clip =
        OverflowClip::new(2, 10.0, 10.0, 40.0, 40.0, 0.0, 0.0).with_active_axes((false, false));
    let element = element_with_clip(Some(clip));
    assert!(visible_through_overflow_clips(&element, 90.0, 90.0));
}

#[test]
fn active_x_and_y_axes_reject_only_their_own_outside_points() {
    let x_clip =
        OverflowClip::new(2, 10.0, 10.0, 40.0, 40.0, 0.0, 0.0).with_active_axes((true, false));
    let y_clip =
        OverflowClip::new(3, 10.0, 10.0, 40.0, 40.0, 0.0, 0.0).with_active_axes((false, true));
    assert!(!visible_through_overflow_clips(
        &element_with_clip(Some(x_clip)),
        5.0,
        20.0
    ));
    assert!(visible_through_overflow_clips(
        &element_with_clip(Some(x_clip)),
        20.0,
        90.0
    ));
    assert!(!visible_through_overflow_clips(
        &element_with_clip(Some(y_clip)),
        20.0,
        5.0
    ));
    assert!(visible_through_overflow_clips(
        &element_with_clip(Some(y_clip)),
        90.0,
        20.0
    ));
}

#[test]
fn rotated_clip_uses_transformed_polygon() {
    let mut element =
        element_with_clip(Some(OverflowClip::new(2, 25.0, 25.0, 50.0, 50.0, 0.0, 0.0)));
    element.rotate_about(45.0, 50.0, 50.0);
    assert!(visible_through_overflow_clips(&element, 50.0, 50.0));
    assert!(!visible_through_overflow_clips(&element, 25.0, 25.0));
}
