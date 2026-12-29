use crate::renderer::backends::html_interactive::style::{
    CssStyle, CssTextAlign, CssTextSpacingTrim, CssTextTransform, CssWhiteSpace,
};

const BASE_FONT_SIZE: f32 = 14.0;
const BASE_LINE_HEIGHT: f32 = 19.6;
const FONT_WEIGHT_THICK: u16 = 700;
const FONT_WEIGHT_BOLDER: u16 = 600;
const FONT_WEIGHT_NORMAL: u16 = 400;
const FONT_WEIGHT_LIGHTER: u16 = 400;
const FONT_SPACING_NEGATIVE_HALF: f32 = -0.5;
const FONT_WEIGHT_THIN: u16 = 300;
const EQUALITY_EPSILON: f32 = 0.01;

#[test]
fn typography_dispatches_known_properties_and_rejects_unknown() {
    let mut style = CssStyle::browser_default();

    assert!(style.apply_typography_property("font-size", "2rem"));
    assert!(style.apply_typography_property("font-weight", "700"));
    assert_eq!(style.font_weight, FONT_WEIGHT_THICK);
    assert!(style.apply_typography_property("font-style", "italic"));
    assert!(style.italic);

    assert!(!style.apply_typography_property("line-height", "160%"));
}

#[test]
fn font_shorthand_sets_size_line_height_family_style_and_weight() {
    let mut style = CssStyle::browser_default();

    style.apply_typography_property(
        "font",
        "italic 300 14px/1.4 'Helvetica Neue', Arial, sans-serif",
    );

    assert_eq!(style.font_size, BASE_FONT_SIZE);
    assert!((style.line_height - BASE_LINE_HEIGHT).abs() < EQUALITY_EPSILON);
    assert_eq!(style.font_family, "'Helvetica Neue', Arial, sans-serif");
    assert_eq!(style.font_weight, FONT_WEIGHT_THIN);
    assert!(style.italic);
}

#[test]
fn normal_font_shorthand_keeps_nonitalic_style() {
    let mut style = CssStyle::browser_default();
    style.apply_typography_property("font", "normal 14px Arial");
    assert_eq!(style.font_size, BASE_FONT_SIZE);
    assert_eq!(style.font_family, "Arial");
    assert!(!style.italic);
}

#[test]
fn invalid_font_shorthand_preserves_the_current_font() {
    let mut style = CssStyle::browser_default();
    let original = (
        style.font_size,
        style.line_height,
        style.font_family.clone(),
        style.font_weight,
    );

    style.apply_typography_property("font", "italic invalid");

    assert_eq!(
        (
            style.font_size,
            style.line_height,
            style.font_family,
            style.font_weight,
        ),
        original
    );
}

#[test]
fn numeric_and_relative_font_weights_preserve_css_weight_values() {
    let mut style = CssStyle::browser_default();
    style.apply_typography_property("font-weight", "600");
    assert_eq!(style.font_weight, FONT_WEIGHT_BOLDER);
    style.apply_typography_property("font-weight", "lighter");
    assert_eq!(style.font_weight, FONT_WEIGHT_LIGHTER);
    style.apply_typography_property("font-weight", "bolder");
    assert_eq!(style.font_weight, FONT_WEIGHT_THICK);
    style.apply_typography_property("font-weight", "normal");
    assert_eq!(style.font_weight, FONT_WEIGHT_NORMAL);
}

#[test]
fn font_family_keeps_current_if_empty() {
    let mut style = CssStyle::browser_default();
    style.font_family = "Noto Sans, sans-serif".to_string();

    style.apply_typography_property("font-family", "  ");

    assert_eq!(style.font_family, "Noto Sans, sans-serif");
}

#[path = "style_typography_declaration_tests_inherited_text_tests.rs"]
mod inherited_text;
