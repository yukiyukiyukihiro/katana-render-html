const VIEWPORT_WIDTH: f32 = 320.0;
const VIEWPORT_HEIGHT: f32 = 240.0;
const CONTENT_X: f32 = 10.0;
const CONTENT_WIDTH: f32 = 40.0;
const CONTENT_HEIGHT: f32 = 20.0;

use super::{HtmlDomBridgeState, json_number};
use crate::renderer::backends::html_document::HtmlDocument;

fn geometry_document() -> (HtmlDomBridgeState, u64) {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse("<p id=target>text</p>"));
    let target = state.document.borrow_mut().get_element_by_id("target");
    assert!(target.is_some());
    let mut node_ids = target.into_iter().collect::<Vec<_>>();
    (state, node_ids.remove(0))
}

fn geometry_fixture(scroll_y: f32, rotation_degrees: f32) -> (HtmlDomBridgeState, u64) {
    let (state, node_id) = geometry_document();
    state.set_layout_metrics(
        VIEWPORT_WIDTH,
        VIEWPORT_HEIGHT,
        scroll_y,
        [(
            node_id,
            CONTENT_X,
            100.0,
            CONTENT_WIDTH,
            CONTENT_HEIGHT,
            rotation_degrees,
        )],
    );
    (state, node_id)
}

#[test]
fn geometry_is_viewport_relative_and_uses_layout_boxes() {
    let (state, node_id) = geometry_fixture(80.0, 0.0);

    assert_eq!(
        state.layout_metrics_json(),
        r#"{"width":320,"height":240,"scrollX":0,"scrollY":80}"#
    );
    assert_eq!(
        state.bounding_client_rect_json(node_id),
        r#"{"x":10,"y":20,"width":40,"height":20,"top":20,"right":50,"bottom":40,"left":10}"#
    );
}

#[test]
fn non_finite_layout_numbers_are_serialized_as_zero() {
    assert_eq!(json_number(f32::NAN), "0");
}

#[test]
fn rotated_layout_box_uses_an_axis_aligned_client_rectangle() {
    let (state, node_id) = geometry_fixture(80.0, 90.0);

    assert_eq!(
        state.bounding_client_rect_json(node_id),
        r#"{"x":20,"y":10,"width":20,"height":40,"top":10,"right":40,"bottom":50,"left":20}"#
    );
}

#[test]
fn half_turn_layout_box_removes_trigonometric_noise() {
    let (state, node_id) = geometry_fixture(0.0, 180.0);

    assert_eq!(
        state.bounding_client_rect_json(node_id),
        r#"{"x":10,"y":100,"width":40,"height":20,"top":100,"right":50,"bottom":120,"left":10}"#
    );
}

#[test]
fn horizontal_scroll_is_applied_once_to_client_geometry_and_metrics() {
    let (state, node_id) = geometry_document();
    state.set_layout_metrics_xy(
        320.0,
        240.0,
        (30.0, 80.0),
        [((node_id, 100.0, 100.0, 40.0, 20.0, 0.0), None)],
    );

    assert_eq!(
        state.layout_metrics_json(),
        r#"{"width":320,"height":240,"scrollX":30,"scrollY":80}"#
    );
    assert_eq!(
        state.bounding_client_rect_json(node_id),
        r#"{"x":70,"y":20,"width":40,"height":20,"top":20,"right":110,"bottom":40,"left":70}"#
    );
}
