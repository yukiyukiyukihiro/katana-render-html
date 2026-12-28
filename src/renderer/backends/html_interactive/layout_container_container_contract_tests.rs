const CORNER_COUNT: usize = 4;

use super::super::style::CssStyle;
use super::super::types::DetailsContext;
use super::{
    HtmlLayoutRenderer,
    helpers::{ContainerGeometry, container_geometry},
};
use crate::renderer::backends::html_browser::HtmlBrowserViewport;
use crate::renderer::backends::html_document::HtmlDocumentNode;
use crate::renderer::backends::html_interactive::types::{
    ElementBox, ElementPositioningContext, OverflowClip,
};
use std::collections::HashMap;

fn geometry(width: f32, style: &CssStyle) -> ContainerGeometry {
    container_geometry(0.0, 0.0, width, style)
}

#[test]
fn auto_container_height_uses_auto_measurement_when_height_is_not_explicit() {
    let viewport = HtmlBrowserViewport {
        width: 320,
        height: 240,
        device_scale_factor: 1.0,
    };
    let mut renderer = HtmlLayoutRenderer::new(viewport, 0.0, &HashMap::new(), None);
    let children = [HtmlDocumentNode::Text("hello".to_string())];
    let mut style = CssStyle::browser_default();
    style.position = super::super::style::CssPosition::Absolute;
    style.height = None;
    let container = renderer.resolve_container_containing_block(
        &children,
        &geometry(300.0, &style),
        &style,
        DetailsContext::NONE,
    );

    assert!(container.is_some_and(|container| container.height > 0.0));
}

#[test]
fn auto_measurement_measure_children_once_without_error() {
    let viewport = HtmlBrowserViewport {
        width: 320,
        height: 240,
        device_scale_factor: 1.0,
    };
    let renderer = HtmlLayoutRenderer::new(viewport, 0.0, &HashMap::new(), None);
    let children = [HtmlDocumentNode::Text("measure".to_string())];
    let style = CssStyle::browser_default();
    let layout_geometry = geometry(300.0, &style);
    let measuring_renderer = renderer.new_auto_measurement_renderer(&layout_geometry);
    let bottom = renderer.render_children_for_auto_measurement(
        measuring_renderer,
        &children,
        &layout_geometry,
        &style,
        DetailsContext::NONE,
    );
    assert!(matches!(bottom, Ok(bottom) if bottom > 0.0));
}

#[test]
fn failed_auto_height_measurement_records_error_and_uses_minimum_height() {
    let viewport = HtmlBrowserViewport {
        width: 320,
        height: 240,
        device_scale_factor: 1.0,
    };
    let mut renderer = HtmlLayoutRenderer::new(viewport, 0.0, &HashMap::new(), None);
    let style = CssStyle::browser_default();

    let height =
        renderer.accept_auto_container_height(Err("measurement failed".to_string()), &style);

    assert_eq!(height, style.minimum_outer_height());
    assert_eq!(renderer.layout_error.as_deref(), Some("measurement failed"));
}

#[test]
fn overflow_clip_and_positioning_helpers_fail_closed_without_an_owner() {
    let viewport = HtmlBrowserViewport {
        width: 320,
        height: 240,
        device_scale_factor: 1.0,
    };
    let mut renderer = HtmlLayoutRenderer::new(viewport, 0.0, &HashMap::new(), None);
    let mut style = CssStyle::browser_default();
    style.overflow = super::super::style::CssOverflow::Clip;
    let geometry = geometry(300.0, &style);
    renderer.record_overflow_clip(0, &geometry, 20.0, &style);
    let element_box = absolute_box_without_owner();
    assert!(!super::overflow_clip_applies_to(&element_box, 1));
}

fn absolute_box_without_owner() -> ElementBox {
    ElementBox {
        node_id: 1,
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 1.0,
        transformed_corners: [(0.0, 0.0); CORNER_COUNT],
        positioning_context: ElementPositioningContext::AbsoluteContainingBlock {
            owner_node_id: None,
            viewport_escape: false,
        },
        positioning_origin_node_id: None,
        participates_in_flow: false,
        ancestor_node_ids: Vec::new(),
        overflow_clips: Vec::new(),
        overflow_clip_axes: (false, false),
        padding_edge: OverflowClip::new(1, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0),
        inline_fragments: Vec::new(),
        static_flow_offset: (0.0, 0.0),
    }
}

#[test]
fn auto_measurement_propagates_existing_layout_error() {
    let viewport = HtmlBrowserViewport {
        width: 320,
        height: 240,
        device_scale_factor: 1.0,
    };
    let renderer = HtmlLayoutRenderer::new(viewport, 0.0, &HashMap::new(), None);
    let style = CssStyle::browser_default();
    let layout_geometry = geometry(300.0, &style);
    let mut measuring_renderer = renderer.new_auto_measurement_renderer(&layout_geometry);
    measuring_renderer.layout_error = Some("existing failure".to_string());

    let result = renderer.render_children_for_auto_measurement(
        measuring_renderer,
        &[],
        &layout_geometry,
        &style,
        DetailsContext::NONE,
    );

    assert!(matches!(result, Err(error) if error == "existing failure"));
}
#[test]
fn sticky_auto_height_override_rejects_missing_and_mismatched_owners() {
    let viewport = HtmlBrowserViewport {
        width: 320,
        height: 240,
        device_scale_factor: 1.0,
    };
    let mut renderer = HtmlLayoutRenderer::new(viewport, 0.0, &HashMap::new(), None);
    renderer.pop_premeasured_auto_container_height(1);
    assert_eq!(
        renderer.layout_error.as_deref(),
        Some("missing sticky auto-height override")
    );
    renderer.layout_error = None;
    let style = CssStyle::browser_default();
    let layout = super::LayoutContext::new(0.0, 0.0, 100.0, &style, DetailsContext::NONE);
    renderer.push_premeasured_auto_container_height(1, &[], layout, &style, 20.0);
    renderer.pop_premeasured_auto_container_height(2);
    assert_eq!(
        renderer.layout_error.as_deref(),
        Some("mismatched sticky auto-height override")
    );
}
