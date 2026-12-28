#[test]
fn border_color_shorthand_expands_two_and_three_sides() {
    let two = super::border_colors("red blue");
    let three = super::border_colors("red blue green");
    assert_eq!(
        two,
        Some(["red", "blue", "red", "blue"].map(str::to_string))
    );
    assert_eq!(
        three,
        Some(["red", "blue", "green", "blue"].map(str::to_string))
    );
}
use super::super::CssStyle;
use crate::renderer::backends::html_interactive::style::CssBorderStyle;

#[test]
fn invalid_border_shorthands_preserve_existing_state() {
    let mut style = CssStyle::browser_default();
    style.apply_border_style("solid dashed dotted none");
    style.border_width = 3.0;

    for invalid in ["unsupported", "solid dashed dotted none hidden"] {
        style.apply_border_style(invalid);
        assert_eq!(style.border_style, CssBorderStyle::Solid);
        assert_eq!(style.border_width, 3.0);
        assert_eq!(style.border_right_style, Some(CssBorderStyle::Dashed));
        assert_eq!(style.border_bottom_style, Some(CssBorderStyle::Dotted));
        assert_eq!(style.border_left_style, Some(CssBorderStyle::None));
    }
}

#[test]
fn invalid_border_side_names_do_not_change_edges() {
    let mut style = CssStyle::browser_default();
    style.apply_border_side("border-diagonal", "4px solid red");
    style.apply_border_side_style("border-diagonal-style", "dashed");
    style.apply_border_side_color("border-diagonal-color", "red");

    assert!(style.border_top_width.is_none());
    assert!(style.border_right_width.is_none());
    assert!(style.border_bottom_width.is_none());
    assert!(style.border_left_width.is_none());
}

#[test]
fn invalid_border_side_style_keeps_prior_edge_and_records_authored_border() {
    let mut style = CssStyle::browser_default();
    style.apply_border_side_style("border-top-style", "solid");
    style.apply_border_side_style("border-top-style", "unsupported");
    style.apply_border_side_style("border-top", "dashed");
    assert_eq!(style.border_top_style, Some(CssBorderStyle::Solid));
    assert!(style.explicit_border);
}

#[test]
fn invalid_border_shorthand_does_not_partially_apply_known_tokens() {
    let mut style = CssStyle::browser_default();
    style.apply_border("3px solid #abcdef");
    style.apply_border("solid bogus");

    assert_eq!(style.border.as_deref(), Some("#abcdef"));
    assert_eq!(style.border_style, CssBorderStyle::Solid);
    assert_eq!(style.border_width, 3.0);
}

#[test]
fn invalid_border_side_shorthand_preserves_the_existing_edge() {
    let mut style = CssStyle::browser_default();
    style.apply_border_side("border-top", "4px solid #abcdef");
    style.apply_border_side("border-top", "solid bogus");

    assert_eq!(style.border_top_width, Some(4.0));
    assert_eq!(style.border_top_style, Some(CssBorderStyle::Solid));
    assert_eq!(style.border_top_color.as_deref(), Some("#abcdef"));
}

#[test]
fn invalid_border_style_and_color_longhands_preserve_prior_values() {
    let mut style = CssStyle::browser_default();
    style.apply_border_style("dashed");
    style.apply_border_color("red");
    style.apply_border_side_style("border-top-style", "dotted");
    style.apply_border_side_color("border-top-color", "blue");
    style.apply_border_style("solid bogus");
    style.apply_border_color("blue bogus");
    style.apply_border_side_style("border-top-style", "solid bogus");
    style.apply_border_side_color("border-top-color", "red bogus");

    assert_eq!(style.border_style, CssBorderStyle::Dashed);
    assert_eq!(style.border.as_deref(), Some("red"));
    assert_eq!(style.border_top_style, Some(CssBorderStyle::Dotted));
    assert_eq!(style.border_top_color.as_deref(), Some("blue"));
}
