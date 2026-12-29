const VIEWPORT_WIDTH: u32 = 320;
const VIEWPORT_HEIGHT: u32 = 240;
const ITEM_COUNT: u64 = 4;

use super::super::layout::{ContainingBlock, HtmlLayoutRenderer};
use super::super::style::{CssLength, CssStyle};
use super::super::types::{DetailsContext, LayoutContext};
use crate::renderer::backends::{
    html_browser::HtmlBrowserViewport, html_document::HtmlDocumentNode,
};
use std::collections::HashMap;

fn renderer(scroll_y: f32) -> HtmlLayoutRenderer {
    renderer_with_scroll(0.0, scroll_y)
}

fn renderer_with_scroll(scroll_x: f32, scroll_y: f32) -> HtmlLayoutRenderer {
    let mut renderer = HtmlLayoutRenderer::new(
        HtmlBrowserViewport {
            width: VIEWPORT_WIDTH,
            height: VIEWPORT_HEIGHT,
            device_scale_factor: 1.0,
        },
        scroll_y,
        &HashMap::new(),
        None,
    );
    renderer.scroll_x = scroll_x;
    renderer
}

fn sticky_style() -> CssStyle {
    let mut style = CssStyle::browser_default();
    style.height = Some(100.0);
    style
}

#[test]
fn sticky_top_tracks_the_scrollport_without_leaving_normal_flow() {
    let mut style = sticky_style();
    style.inset_top = Some(12.0);

    assert_eq!(renderer(300.0).sticky_y(&style, 40.0), 312.0);
}

#[test]
fn sticky_top_stops_at_the_containing_block_bottom() {
    let mut renderer = renderer(500.0);
    renderer.push_containing_block(ContainingBlock {
        owner_node_id: None,
        x: 0.0,
        y: 0.0,
        width: 320.0,
        height: 500.0,
        establishes_fixed_containing_block: false,
    });
    let mut style = sticky_style();
    style.inset_top = Some(0.0);

    assert_eq!(renderer.sticky_y(&style, 40.0), 400.0);
}

#[test]
fn sticky_bottom_moves_an_element_inside_the_scrollport() {
    let mut style = sticky_style();
    style.inset_bottom = Some(10.0);

    assert_eq!(renderer(0.0).sticky_y(&style, 200.0), 130.0);
}

#[test]
fn sticky_without_explicit_height_uses_the_minimum_outer_height() {
    let mut style = CssStyle::browser_default();
    style.inset_bottom = Some(10.0);
    style.min_height = 80.0;

    assert_eq!(renderer(0.0).sticky_y(&style, 200.0), 150.0);
}

#[test]
fn sticky_with_auto_vertical_insets_keeps_its_natural_position_past_parent_end() {
    const PARENT_HEIGHT: f32 = 1000.0;
    const STATIC_Y: f32 = 950.0;
    let attributes = [(
        "style".to_owned(),
        "position:sticky;top:auto;bottom:auto;height:100px".to_owned(),
    )];
    let style = CssStyle::from_element("div", &attributes, &CssStyle::browser_default());
    let mut renderer = renderer(500.0);
    renderer.push_containing_block(containing_block(PARENT_HEIGHT));

    assert_eq!(renderer.sticky_y(&style, STATIC_Y), STATIC_Y);
}

#[test]
fn auto_height_sticky_measurement_uses_the_container_start_for_normal_flow() {
    let parent = parent_style();
    let style = sticky_auto_height_style(&parent);
    let children = [HtmlDocumentNode::Element {
        node_id: 2,
        tag: "div".to_string(),
        attributes: vec![("style".to_string(), "height:180px".to_string())],
        children: Vec::new(),
    }];
    let mut renderer = renderer(0.0);

    let height = renderer.auto_container_outer_height(
        &children,
        LayoutContext::new(0.0, 900.0, 200.0, &parent, DetailsContext::NONE),
        &style,
    );

    assert_eq!(height, 180.0);
}

#[test]
fn sticky_left_and_right_follow_the_horizontal_scrollport() {
    let mut style = sticky_style();
    style.width = Some(CssLength::Px(100.0));
    style.inset_left = Some(12.0);
    assert_eq!(
        renderer_with_scroll(30.0, 0.0).sticky_x(&style, 0.0, 320.0),
        42.0
    );

    style.inset_left = None;
    style.inset_right = Some(10.0);
    assert_eq!(
        renderer_with_scroll(30.0, 0.0).sticky_x(&style, 300.0, 320.0),
        240.0
    );
}

#[test]
fn sticky_x_resolves_percentage_width_and_containing_block_clamp() {
    let mut style = sticky_style();
    style.width = Some(CssLength::Percent(0.5));
    style.inset_right = Some(10.0);
    assert_eq!(
        renderer_with_scroll(30.0, 0.0).sticky_x(&style, 300.0, 160.0),
        260.0
    );

    style.width = Some(CssLength::Px(80.0));
    style.inset_right = None;
    let mut renderer = renderer_with_scroll(30.0, 0.0);
    renderer.push_containing_block(ContainingBlock {
        owner_node_id: None,
        x: 50.0,
        y: 0.0,
        width: 180.0,
        height: 240.0,
        establishes_fixed_containing_block: false,
    });
    assert_eq!(renderer.sticky_x(&style, 0.0, 320.0), 50.0);
    assert_eq!(renderer.sticky_x(&style, 120.0, 320.0), 120.0);
    assert_eq!(renderer.sticky_x(&style, 200.0, 320.0), 150.0);
}

#[test]
fn sticky_right_uses_the_minimum_outer_width_when_width_is_auto() {
    let attributes = [(
        "style".to_owned(),
        "position: sticky; right: 10px; min-width: 25%; padding: 0 5px".to_owned(),
    )];
    let style = CssStyle::from_element("div", &attributes, &CssStyle::browser_default());

    assert_eq!(
        renderer_with_scroll(30.0, 0.0).sticky_x(&style, 300.0, 160.0),
        290.0
    );
}

fn multicolumn_children() -> Vec<HtmlDocumentNode> {
    (0..ITEM_COUNT)
        .map(|node_id| HtmlDocumentNode::Element {
            node_id,
            tag: "div".to_string(),
            attributes: vec![("style".to_string(), "height:100px".to_string())],
            children: Vec::new(),
        })
        .collect()
}

#[path = "layout_sticky_auto_height_tests.rs"]
mod auto_height;
use auto_height::{containing_block, parent_style, sticky_auto_height_style};
