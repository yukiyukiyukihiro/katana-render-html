const INPUT_WIDTH: f32 = 160.0;
const INPUT_HEIGHT: f32 = 24.0;
const VIEWPORT_WIDTH: u32 = 300;
const VIEWPORT_HEIGHT: u32 = 120;

use super::{HtmlLayoutRenderer, InputGeometry};
use crate::renderer::backends::html_browser::HtmlBrowserViewport;
use crate::renderer::backends::html_interactive::tests::first_text_x;
use crate::renderer::backends::html_interactive::{
    constants::INPUT_TEXT_LEFT_PADDING,
    style::{CssStyle, CssTextAlign},
    text_metrics::text_width,
};
use std::collections::HashMap;

fn test_geometry() -> InputGeometry {
    InputGeometry {
        x: 0.0,
        y: 0.0,
        width: INPUT_WIDTH,
        height: INPUT_HEIGHT,
    }
}

fn paint_text_x(style: &CssStyle) -> f32 {
    let viewport = HtmlBrowserViewport {
        width: VIEWPORT_WIDTH,
        height: VIEWPORT_HEIGHT,
        device_scale_factor: 1.0,
    };
    let geometry = test_geometry();
    let mut renderer = HtmlLayoutRenderer::new(viewport, 0.0, &HashMap::new(), None);
    renderer.paint_input_value("AB", geometry, style);
    let painted = first_text_x(&renderer.svg);
    assert!(painted.is_some());
    let mut positions = painted.into_iter().collect::<Vec<_>>();
    positions.remove(0)
}

fn expected_end_aligned_x(style: &CssStyle) -> f32 {
    let geometry = test_geometry();
    let left = if style.padding_left > 0.0 {
        style.border_left_width() + style.padding_left
    } else {
        INPUT_TEXT_LEFT_PADDING
    };
    let right = if style.padding_right > 0.0 {
        style.border_right_width() + style.padding_right
    } else {
        INPUT_TEXT_LEFT_PADDING
    };
    let available = (geometry.width - left - right).max(0.0);
    geometry.x + left + (available - text_width("AB", style)).max(0.0)
}

#[test]
fn paint_input_value_uses_default_text_inset_when_paddings_are_empty() {
    let mut style = CssStyle::browser_default();
    style.text_align = CssTextAlign::Start;
    style.padding_left = 0.0;
    style.padding_right = 0.0;

    assert_eq!(paint_text_x(&style), INPUT_TEXT_LEFT_PADDING);
}

#[test]
fn paint_input_value_uses_border_and_padding_inset_when_padding_is_positive() {
    let mut default_style = CssStyle::browser_default();
    default_style.text_align = CssTextAlign::End;
    let default_x = paint_text_x(&default_style);
    let mut padded_style = CssStyle::browser_default();
    padded_style.text_align = CssTextAlign::End;
    padded_style.padding_left = 8.0;
    padded_style.padding_right = 8.0;
    padded_style.border_width = 1.0;
    let padded_x = paint_text_x(&padded_style);

    assert_eq!(default_x, expected_end_aligned_x(&default_style));
    assert_eq!(padded_x, expected_end_aligned_x(&padded_style));
    assert!(
        padded_x >= default_x,
        "default_x={default_x}, padded_x={padded_x}"
    );
}
