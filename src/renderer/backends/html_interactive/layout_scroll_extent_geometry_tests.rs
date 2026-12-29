use super::super::super::html_browser::HtmlBrowserViewport;
use super::super::layout::HtmlLayoutRenderer;
use super::super::types::{ElementPositioningContext, OverflowClip};
use super::{Point, PolygonScratch, RECT_CORNER_COUNT, axis_aligned, plane, polygon};
use std::collections::HashMap;

const NON_FINITE_GEOMETRY_ERROR: &str = "scrollable overflow contains non-finite geometry";
const OWNER_VIEWPORT_WIDTH: u32 = 10;
const OWNER_VIEWPORT_HEIGHT: u32 = 8;

fn clip(width: f32, height: f32) -> OverflowClip {
    OverflowClip::new(1, 0.0, 0.0, width, height, 0.0, 0.0)
}

fn viewport(left: f64, top: f64, width: f64, height: f64) -> [Point; RECT_CORNER_COUNT] {
    [
        (left, top),
        (left + width, top),
        (left + width, top + height),
        (left, top + height),
    ]
}

#[test]
fn viewport_clipping_returns_empty_for_collapsed_and_disjoint_geometry() {
    let viewport = viewport(20.0, 30.0, 5.0, 7.0);
    for width in [0.0, 10.0] {
        assert_eq!(
            polygon::clip_viewport_polygon(&clip(width, 10.0), &viewport)
                .map(|polygon| polygon.is_empty()),
            Ok(true)
        );
    }
}

#[test]
fn viewport_clip_propagates_intersection_errors_from_both_planes() {
    const INSIDE_X: f64 = 0.5;
    const PAST_RIGHT_X: f64 = 2.0;
    const INNER_Y: f64 = f64::MAX / 2.0;
    for (left, right) in [(-INSIDE_X, INSIDE_X), (INSIDE_X, PAST_RIGHT_X)] {
        let viewport = [
            (left, -f64::MAX),
            (right, INNER_Y),
            (right, f64::MAX),
            (left, -INNER_Y),
        ];
        assert_eq!(
            polygon::clip_viewport_polygon(&clip(1.0, 1.0), &viewport)
                .err()
                .as_deref(),
            Some(NON_FINITE_GEOMETRY_ERROR),
            "viewport x range {left} to {right}"
        );
    }
}

#[test]
fn viewport_polygon_intersection_keeps_all_four_clip_boundaries() -> Result<(), String> {
    let polygon =
        polygon::clip_viewport_polygon(&clip(10.0, 8.0), &viewport(-1.0, -1.0, 12.0, 10.0))?;
    assert_eq!(polygon.len(), RECT_CORNER_COUNT);
    for corner in [(0.0, 0.0), (10.0, 0.0), (10.0, 8.0), (0.0, 8.0)] {
        assert!(
            polygon.contains(&corner),
            "missing clipped corner {corner:?}"
        );
    }
    Ok(())
}

#[test]
fn viewport_clipping_respects_each_active_axis() -> Result<(), String> {
    let input = viewport(-5.0, -7.0, 20.0, 20.0);
    let cases = [
        ((false, false), (-5.0, -7.0, 15.0, 13.0)),
        ((true, false), (0.0, -7.0, 10.0, 13.0)),
        ((false, true), (-5.0, 0.0, 15.0, 8.0)),
        ((true, true), (0.0, 0.0, 10.0, 8.0)),
    ];
    for (axes, (left, top, right, bottom)) in cases {
        let actual =
            polygon::clip_viewport_polygon(&clip(10.0, 8.0).with_active_axes(axes), &input)?;
        assert_eq!(actual.len(), RECT_CORNER_COUNT, "axes: {axes:?}");
        for corner in [(left, top), (right, top), (right, bottom), (left, bottom)] {
            assert!(
                actual.contains(&corner),
                "axes: {axes:?}, corner: {corner:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn collapsed_polygon_with_no_active_normal_cannot_expose_viewport_pixels() {
    let mut collapsed = clip(10.0, 8.0);
    collapsed.transformed_corners = [(0.0, 0.0); RECT_CORNER_COUNT];
    assert_eq!(
        polygon::clip_viewport_polygon(&collapsed, &viewport(0.0, 0.0, 10.0, 8.0)),
        Ok(Vec::new())
    );
}

fn owner_renderer() -> HtmlLayoutRenderer {
    let viewport = HtmlBrowserViewport {
        width: OWNER_VIEWPORT_WIDTH,
        height: OWNER_VIEWPORT_HEIGHT,
        device_scale_factor: 1.0,
    };
    let mut renderer = HtmlLayoutRenderer::new(viewport, 0.0, &HashMap::new(), None);
    renderer.start_element_box(1, ElementPositioningContext::InFlow, true, None);
    renderer
}

#[test]
fn owner_polygon_keeps_inactive_axes_and_rejects_a_collapsed_active_axis() {
    let points = viewport(1.0, 2.0, 3.0, 4.0).to_vec();
    let indices = HashMap::from([(1, 0)]);
    let mut renderer = owner_renderer();
    for (axes, expected) in [((false, false), true), ((true, false), false)] {
        renderer.element_boxes[0].overflow_clip_axes = axes;
        let mut scratch = PolygonScratch {
            first: points.clone(),
            second: Vec::new(),
        };
        let mut first = true;
        let result = polygon::clip_owner_polygon(
            &clip(10.0, 8.0),
            &renderer.element_boxes,
            &indices,
            &mut scratch,
            &mut first,
        );
        assert_eq!(result, Ok(expected), "axes: {axes:?}");
        assert!(first);
        assert_eq!(scratch.first, points);
        assert!(scratch.second.is_empty());
        if expected {
            assert_eq!(
                axis_aligned::polygon_right_bottom(scratch.current(first)),
                Ok(Some((4.0, 6.0)))
            );
        }
    }
}

#[path = "layout_scroll_extent_owner_index_tests.rs"]
mod owner_index_tests;

#[path = "layout_scroll_extent_geometry_finite_rejects_tests.rs"]
mod finite_rejects;
