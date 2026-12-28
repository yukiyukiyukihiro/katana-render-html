const ORIGIN_X: f32 = 10.0;
const ORIGIN_Y: f32 = 20.0;
const CONTAINING_WIDTH: f32 = 200.0;

use super::{
    ContainingBlock, CssStyle, HtmlLayoutRenderer, auto_vertical_share, horizontal_position,
    vertical_position,
};
use crate::renderer::backends::html_browser::HtmlBrowserViewport;
use std::collections::HashMap;

fn containing_block() -> ContainingBlock {
    ContainingBlock {
        owner_node_id: None,
        x: ORIGIN_X,
        y: ORIGIN_Y,
        width: CONTAINING_WIDTH,
        height: 100.0,
        establishes_fixed_containing_block: false,
    }
}

#[test]
fn positions_without_insets_preserve_the_static_flow_position() {
    let style = CssStyle::browser_default();
    assert_eq!(
        horizontal_position(containing_block(), &style, 35.0),
        (35.0, 200.0)
    );
    assert_eq!(
        vertical_position(containing_block(), &style, 47.0),
        (47.0, None)
    );
}

#[test]
fn horizontal_position_honors_right_inset_with_explicit_width() {
    let mut style = CssStyle::browser_default();
    style.width = Some(super::super::style::CssLength::Px(50.0));
    style.inset_right = Some(15.0);

    assert_eq!(
        horizontal_position(containing_block(), &style, 35.0),
        (145.0, 50.0)
    );
}

#[test]
fn vertical_auto_margins_center_an_explicit_height_between_insets() {
    let mut style = CssStyle::browser_default();
    style.inset_top = Some(0.0);
    style.inset_bottom = Some(0.0);
    style.height = Some(40.0);
    style.margin_top_auto = true;
    style.margin_bottom_auto = true;

    assert_eq!(
        vertical_position(containing_block(), &style, 47.0),
        (50.0, Some(40.0))
    );
}

#[test]
fn vertical_auto_margin_has_no_share_without_complete_geometry() {
    assert_eq!(
        auto_vertical_share(100.0, Some(0.0), None, Some(40.0), 1),
        0.0
    );
}

#[test]
fn container_stacks_are_updated_on_push_and_pop() {
    let viewport = HtmlBrowserViewport {
        width: 320,
        height: 240,
        device_scale_factor: 1.0,
    };
    let mut renderer = HtmlLayoutRenderer::new(viewport, 0.0, &HashMap::new(), None);
    let block = containing_block();

    assert!(renderer.ownership.containing_blocks.is_empty());
    renderer.push_containing_block(block);
    assert_eq!(renderer.ownership.containing_blocks.len(), 1);
    assert_eq!(renderer.ownership.containing_blocks[0].x, block.x);
    assert_eq!(renderer.ownership.containing_blocks[0].y, block.y);
    assert_eq!(renderer.ownership.containing_blocks[0].width, block.width);
    assert_eq!(renderer.ownership.containing_blocks[0].height, block.height);

    renderer.pop_containing_block();
    assert!(renderer.ownership.containing_blocks.is_empty());
}

#[test]
fn absolute_explicit_width_overflows_and_max_width_still_applies() {
    let mut containing = containing_block();
    containing.width = 45.0;
    let fixed = CssStyle::from_attributes(
        &[("style".to_string(), "width:60px".to_string())],
        &CssStyle::browser_default(),
    );
    let bounded = CssStyle::from_attributes(
        &[("style".to_string(), "width:60px;max-width:50px".to_string())],
        &CssStyle::browser_default(),
    );

    assert_eq!(horizontal_position(containing, &fixed, 35.0), (35.0, 60.0));
    assert_eq!(
        horizontal_position(containing, &bounded, 35.0),
        (35.0, 50.0)
    );
}

#[test]
fn absolute_two_insets_stretch_auto_width_but_explicit_width_keeps_ltr_left() {
    let mut containing = containing_block();
    containing.width = 45.0;
    let fixed = CssStyle::from_attributes(
        &[(
            "style".to_string(),
            "width:60px;left:5px;right:10px".to_string(),
        )],
        &CssStyle::browser_default(),
    );
    let automatic = CssStyle::from_attributes(
        &[("style".to_string(), "left:5px;right:10px".to_string())],
        &CssStyle::browser_default(),
    );

    assert_eq!(horizontal_position(containing, &fixed, 35.0), (15.0, 60.0));
    assert_eq!(
        horizontal_position(containing, &automatic, 35.0),
        (15.0, 30.0)
    );
}
