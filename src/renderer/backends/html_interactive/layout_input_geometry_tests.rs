use super::{INPUT_HEIGHT, character_width_for_size, input_geometry};
use crate::markdown::svg_rasterize::SvgRasterizeOps;
use crate::renderer::backends::html_interactive::control_style::ua_control_style;
use crate::renderer::backends::html_interactive::style::CssStyle;

#[test]
fn input_size_attribute_scales_intrinsic_width() {
    let style = CssStyle::browser_default();
    let small = input_geometry(
        0.0,
        0.0,
        500.0,
        &[("size".to_string(), "10".to_string())],
        &style,
    );
    let large = input_geometry(
        0.0,
        0.0,
        500.0,
        &[("size".to_string(), "20".to_string())],
        &style,
    );
    assert!(small.width < large.width);
    assert!(large.height >= INPUT_HEIGHT);
}

#[test]
fn invalid_input_size_uses_the_default_intrinsic_width() {
    let style = CssStyle::browser_default();
    let default_geometry = input_geometry(0.0, 0.0, 500.0, &[], &style);
    let invalid_geometry = input_geometry(
        0.0,
        0.0,
        500.0,
        &[("size".to_string(), "invalid".to_string())],
        &style,
    );

    assert_eq!(invalid_geometry.width, default_geometry.width);
}

#[test]
fn unavailable_input_font_uses_the_text_width_fallback() {
    let mut style = CssStyle::browser_default();
    style.font_family = "KRR Unavailable Input Font 7f91".to_string();
    let size = 10;
    assert!(
        SvgRasterizeOps::html_input_character_metrics(
            style.used_font_family(),
            style.font_size,
            style.font_weight,
            style.italic,
        )
        .is_none()
    );

    let representative =
        super::text_width("0", &style).max(style.font_size * style.text_character_width_factor());
    assert_eq!(
        character_width_for_size(size, &style),
        (representative * size as f32).ceil()
    );
}

#[test]
fn author_width_and_height_override_intrinsic_control_size() {
    let style = CssStyle::from_element(
        "input",
        &[(
            "style".to_string(),
            "width: 240px; height: 40px".to_string(),
        )],
        &CssStyle::browser_default(),
    );
    let geometry = input_geometry(0.0, 0.0, 500.0, &[], &style);
    assert_eq!(geometry.width, 240.0);
    assert_eq!(geometry.height, 40.0);
}

#[test]
fn intrinsic_input_width_includes_resolved_padding_and_border() {
    let inherited = CssStyle::browser_default();
    let plain = CssStyle::from_element("input", &[], &inherited);
    let authored = CssStyle::from_element(
        "input",
        &[(
            "style".to_string(),
            "padding:10px;border:3px solid".to_string(),
        )],
        &inherited,
    );
    let plain_width = input_geometry(0.0, 0.0, 500.0, &[], &plain).width;
    let authored_width = input_geometry(0.0, 0.0, 500.0, &[], &authored).width;
    assert!(authored_width > plain_width);
}

#[test]
fn intrinsic_input_width_uses_the_resolved_font_metrics_when_available() {
    let mut style = ua_control_style(&CssStyle::browser_default());
    style.font_family = "Arial".to_string();

    let geometry = input_geometry(
        0.0,
        0.0,
        500.0,
        &[("size".to_string(), "20".to_string())],
        &style,
    );

    assert!(geometry.width > 0.0);
    assert!(geometry.width.is_finite());
}

#[cfg(target_os = "macos")]
#[test]
fn mac_input_default_width_uses_blink_character_metrics() {
    let style = ua_control_style(&CssStyle::browser_default());
    let geometry = input_geometry(0.0, 0.0, 500.0, &[], &style);
    assert!(
        (geometry.width - 145.0).abs() < 0.01,
        "width {}",
        geometry.width
    );
}
