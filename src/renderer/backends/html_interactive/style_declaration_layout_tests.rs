use super::super::super::rotation::{css_identity_transform, css_rotation_degrees};
use crate::renderer::backends::html_interactive::style::CssStyle;

#[test]
fn apply_invalid_transform_keeps_previous_rotation() {
    let mut style = CssStyle::browser_default();
    style.rotation_degrees = 15.0;

    style.apply("transform", "invalid");

    assert_eq!(style.rotation_degrees, 15.0);
}

#[test]
fn apply_transform_parses_known_units() {
    let mut style = CssStyle::browser_default();

    style.apply("transform", "rotate(0.5turn)");
    assert!((style.rotation_degrees - 180.0).abs() < f32::EPSILON);

    style.apply("transform", "none");
    assert!((style.rotation_degrees - 0.0).abs() < f32::EPSILON);
}

#[test]
fn identity_translate_establishes_a_fixed_containing_block_without_rotation() {
    let mut style = CssStyle::browser_default();

    style.apply("transform", "translateX(0)");

    assert!(style.has_transform);
    assert_eq!(style.rotation_degrees, 0.0);

    let mut invalid = CssStyle::browser_default();
    invalid.apply("transform", "translateZ(0%)");
    assert!(!invalid.has_transform);
}

#[test]
fn identity_translate_parser_accepts_only_valid_zero_translations() {
    assert!(css_identity_transform("translateZ(0px)"));
    assert!(css_identity_transform("translateX(0%)"));
    assert!(css_identity_transform("TRANSLATEY(0)"));
    assert!(!css_identity_transform("translateZ(0%)"));
    assert!(!css_identity_transform("translateX (0)"));
    assert!(!css_identity_transform("translateX(1px)"));
    assert!(!css_identity_transform("translateX(invalid)"));
}

#[test]
fn invalid_appearance_and_rotation_units_preserve_state() {
    let mut style = CssStyle::browser_default();
    style.appearance_none = true;

    style.apply("appearance", "unsupported");

    assert!(style.appearance_none);
    assert_eq!(css_rotation_degrees("rotate(10grad)"), None);
}

#[test]
fn apply_invalid_line_height_preserves_previous_state() {
    let mut style = CssStyle::browser_default();
    let (original_line_height, original_line_height_factor) =
        (style.line_height, style.line_height_factor);

    style.apply("line-height", "invalid");

    assert_eq!(style.line_height, original_line_height);
    assert_eq!(style.line_height_factor, original_line_height_factor);
}

#[test]
fn invalid_color_preserves_the_previous_valid_color() {
    let mut style = CssStyle::browser_default();

    style.apply("color", "#123456");
    style.apply("color", "invalid");

    assert_eq!(style.color, "#123456");
    assert!(style.explicit_color);

    style.apply("color", "transparent");
    assert_eq!(style.color, "transparent");

    style.apply("color", "currentColor");
    assert_eq!(style.color, "currentColor");
}

#[test]
fn inherited_color_values_keep_the_parent_used_color_explicit() {
    let mut parent = CssStyle::browser_default();
    parent.color = "#cc0000".to_string();
    for value in ["inherit", "unset", "currentColor"] {
        let style = CssStyle::from_element(
            "a",
            &[("style".to_string(), format!("color:{value}"))],
            &parent,
        );
        assert_eq!(style.color, "#cc0000", "{value}");
        assert!(style.explicit_color, "{value}");
    }
}

#[test]
fn initial_color_is_explicit_black_instead_of_the_parent_color() {
    let mut parent = CssStyle::browser_default();
    parent.color = "#cc0000".to_string();
    let style = CssStyle::from_element(
        "a",
        &[("style".to_string(), "color:initial".to_string())],
        &parent,
    );

    assert_eq!(style.color, "#000000");
    assert!(style.explicit_color);
}

#[test]
fn apply_opacity_with_finite_value_clamps_to_valid_range() {
    let mut style = CssStyle::browser_default();
    style.opacity = 0.5;

    style.apply("opacity", "2.0");

    assert_eq!(style.opacity, 1.0);

    style.apply("opacity", "NaN");
    assert_eq!(style.opacity, 1.0);

    style.apply("opacity", "invalid");
    assert_eq!(style.opacity, 1.0);
}

#[test]
fn rotation_with_unsupported_unit_is_ignored() {
    let mut style = CssStyle::browser_default();
    style.rotation_degrees = 90.0;
    style.apply("transform", "rotate(10foo)");

    assert_eq!(style.rotation_degrees, 90.0);
}

#[test]
fn css_rotation_unknown_unit_returns_none() {
    assert!(css_rotation_degrees("rotate(1foo)").is_none());
}

#[test]
fn columns_shorthand_and_break_inside_are_parsed() {
    let inherited = CssStyle::browser_default();
    let style = CssStyle::from_attributes(
        &[(
            "style".to_string(),
            "columns: 2 280px; column-gap: 32px; break-inside: avoid".to_string(),
        )],
        &inherited,
    );

    assert_eq!(style.column_count, Some(2));
    assert_eq!(style.column_width, Some(280.0));
    assert_eq!(style.column_gap, 32.0);
    assert!(style.break_inside_avoid);
}

#[test]
fn border_collapse_parses_as_a_table_layout_flag() {
    let inherited = CssStyle::browser_default();
    let collapsed = CssStyle::from_attributes(
        &[("style".to_string(), "border-collapse:collapse".to_string())],
        &inherited,
    );
    let separate = CssStyle::from_attributes(
        &[("style".to_string(), "border-collapse:separate".to_string())],
        &collapsed,
    );

    assert!(collapsed.border_collapse);
    assert!(!separate.border_collapse);
}

#[test]
fn row_gap_normal_resets_only_row_gap() {
    let mut style = CssStyle::browser_default();
    style.row_gap = Some(12.0);

    style.apply("row-gap", "normal");

    assert_eq!(style.row_gap, Some(0.0));
}
