use super::{
    CssClear, CssLength, CssStyle, CssTaffyLengthAuto, CssVerticalAlign, normalized_property_name,
};
use std::borrow::Cow;

type HtmlNodeAttributes = [(String, String)];
type ElementTagAndAttributes<'a> = (&'a str, &'a HtmlNodeAttributes);

#[test]
fn percentage_box_shorthands_preserve_values_for_layout() {
    let mut style = CssStyle::browser_default();
    style.apply("padding", "10% 5px");
    style.apply("margin", "auto 20%");
    style.apply("inset", "10% auto");
    let expected_padding = Some(CssLength::Percent(0.1));
    let expected_margin = Some(CssTaffyLengthAuto::Length(CssLength::Percent(0.2)));
    let expected_inset = Some(CssTaffyLengthAuto::Length(CssLength::Percent(0.1)));
    assert_eq!(style.taffy_box_overrides.padding[0], expected_padding);
    assert_eq!(style.taffy_box_overrides.padding[2], expected_padding);
    assert_eq!(style.taffy_box_overrides.margin[1], expected_margin);
    assert_eq!(style.taffy_box_overrides.margin[3], expected_margin);
    assert_eq!(style.taffy_box_overrides.inset[0], expected_inset);
    assert_eq!(style.taffy_box_overrides.inset[2], expected_inset);
    let padding = style.taffy_box_overrides.padding;
    let margin = style.taffy_box_overrides.margin;
    style.apply("padding", "10% invalid");
    style.apply("margin", "20% invalid");
    assert_eq!(style.taffy_box_overrides.padding, padding);
    assert_eq!(style.taffy_box_overrides.margin, margin);
}

#[test]
fn heading_margins_follow_author_font_size_for_all_small_headings() {
    use super::super::constants::{H4_MARGIN_SCALE, H5_MARGIN_SCALE, H6_MARGIN_SCALE};

    const FONT_SIZE: f32 = 20.0;
    for (tag, scale) in [
        ("h4", H4_MARGIN_SCALE),
        ("h5", H5_MARGIN_SCALE),
        ("h6", H6_MARGIN_SCALE),
    ] {
        let style = CssStyle::from_element(
            tag,
            &[("style".to_string(), "font-size:20px".to_string())],
            &CssStyle::browser_default(),
        );
        assert_eq!(style.margin_top, FONT_SIZE * scale);
        assert_eq!(style.margin_bottom, FONT_SIZE * scale);
    }
}

#[test]
fn border_shorthand_resolves_standard_width_keywords() {
    const THIN: f32 = 1.0;
    const MEDIUM: f32 = 3.0;
    const THICK: f32 = 5.0;
    let mut style = CssStyle::browser_default();
    for (declaration, width) in [
        ("thin solid red", THIN),
        ("medium solid red", MEDIUM),
        ("thick solid red", THICK),
    ] {
        style.apply("border", declaration);
        assert_eq!(style.border_left_width(), width);
        assert_eq!(style.border_right_width(), width);
    }
}

#[test]
fn alignment_and_clear_can_change_to_baseline_and_right() {
    let inherited = CssStyle::browser_default();
    let middle = CssStyle::from_element(
        "span",
        &[("style".to_string(), "vertical-align:middle".to_string())],
        &inherited,
    );
    assert_eq!(middle.vertical_align, CssVerticalAlign::Middle);
    let style = CssStyle::from_element(
        "span",
        &[(
            "style".to_string(),
            "vertical-align:middle;vertical-align:baseline;clear:right".to_string(),
        )],
        &inherited,
    );
    assert_eq!(style.vertical_align, CssVerticalAlign::Baseline);
    assert_eq!(style.clear, CssClear::Right);
}

#[path = "style_property_case_mixed_match_tests.rs"]
mod mixed_match;
