const INSET_COUNT: usize = 4;

use super::{CssLength, CssStyle};

#[test]
fn dimensions_ignore_unknown_names_and_restore_auto_minimum_height() {
    let mut style = CssStyle::browser_default();
    style.apply_width_dimension("unknown", "12px");
    style.min_height = 10.0;

    style.apply_minimum_height("auto");

    assert_eq!(style.min_height, 0.0);
    assert!(style.automatic_min_height);
}

#[test]
fn inset_ignores_invalid_shorthand_and_unknown_longhand() {
    let mut style = CssStyle::browser_default();
    style.apply_inset("inset", "1px 2px 3px 4px 5px");
    style.apply_inset("inline-start", "9px");

    assert!(style.inset_top.is_none());
    assert!(style.inset_left.is_none());
}

#[test]
fn inset_shorthand_expands_auto_and_signed_lengths_atomically() {
    for (value, expected) in [
        ("auto", [None; 4]),
        ("0 auto", [Some(0.0), None, Some(0.0), None]),
        ("auto -2px 3px", [None, Some(-2.0), Some(3.0), Some(-2.0)]),
        ("0 auto 0 0", [Some(0.0), None, Some(0.0), Some(0.0)]),
    ] {
        let mut style = CssStyle::browser_default();
        style.apply_inset("inset", value);
        assert_eq!(insets(&style), expected, "{value}");
        style.apply_inset("inset", "0 auto invalid 0");
        assert_eq!(
            insets(&style),
            expected,
            "invalid shorthand must preserve {value}"
        );
    }
}

#[test]
fn inset_longhand_preserves_invalid_values_and_resets_auto() {
    let mut style = CssStyle::browser_default();
    for name in ["top", "right", "bottom", "left"] {
        style.apply_inset(name, "12px");
        style.apply_inset(name, "invalid");
    }
    assert_eq!(insets(&style), [Some(12.0); 4]);
    for name in ["top", "right", "bottom", "left"] {
        style.apply_inset(name, "AUTO");
    }
    assert_eq!(insets(&style), [None; 4]);
}

fn insets(style: &CssStyle) -> [Option<f32>; INSET_COUNT] {
    [
        style.inset_top,
        style.inset_right,
        style.inset_bottom,
        style.inset_left,
    ]
}

#[test]
fn percentage_block_length_rejects_negative_and_non_finite_values() {
    let style = CssStyle::browser_default();

    assert!(style.block_length("-1%").is_none());
    assert!(style.block_length("NaN%").is_none());
}

#[test]
fn minimum_height_updates_value_when_length_is_specified() {
    let mut style = CssStyle::browser_default();
    style.automatic_min_height = true;
    style.min_height = 5.0;

    style.apply_minimum_height("10px");

    assert_eq!(style.min_height, 10.0);
    assert!(!style.automatic_min_height);

    style.apply_minimum_height("invalid");
    assert_eq!(style.min_height, 10.0);
    assert!(!style.automatic_min_height);
}

#[test]
fn maximum_height_none_clears_percentage_provenance_but_invalid_keeps_value() {
    let mut style = CssStyle::browser_default();
    style.apply_dimensions("max-height", "50%");
    assert!(style.taffy_box_overrides.block_size[2].is_some());

    style.apply_dimensions("max-height", "none");
    assert_eq!(style.taffy_box_overrides.block_size[2], None);
    assert_eq!(style.max_height, None);

    style.apply_dimensions("max-height", "40px");
    style.apply_dimensions("max-height", "invalid");
    assert_eq!(style.max_height, Some(40.0));
}

#[test]
fn automatic_block_sizes_clear_percentage_provenance_when_they_are_valid() {
    let mut style = CssStyle::browser_default();

    style.apply_dimensions("height", "50%");
    style.apply_dimensions("height", "auto");
    assert_eq!(style.taffy_box_overrides.block_size[0], None);
    assert!(style.explicit_height_auto);
    assert_eq!(style.height, None);

    style.apply_dimensions("min-height", "50%");
    style.apply_dimensions("min-height", "auto");
    assert_eq!(style.taffy_box_overrides.block_size[1], None);
    assert!(style.automatic_min_height);
}

#[test]
fn invalid_height_and_maximum_auto_preserve_the_previous_declaration() {
    let mut style = CssStyle::browser_default();
    style.apply_dimensions("height", "40px");
    style.apply_dimensions("height", "invalid");
    assert_eq!(style.height, Some(40.0));
    assert!(!style.explicit_height_auto);

    style.percentage_height_basis = Some(200.0);
    style.apply_dimensions("max-height", "50%");
    style.apply_dimensions("max-height", "auto");
    assert_eq!(style.max_height, Some(100.0));
    assert_eq!(
        style.taffy_box_overrides.block_size[2],
        Some(CssLength::Percent(0.5))
    );
}

#[test]
fn invalid_block_sizes_preserve_the_previous_percentage_override() {
    let mut style = CssStyle::browser_default();
    style.apply_dimensions("height", "50%");
    style.apply_dimensions("height", "invalid");
    assert_eq!(
        style.taffy_box_overrides.block_size[0],
        Some(CssLength::Percent(0.5))
    );

    style.apply_dimensions("min-height", "25%");
    style.apply_dimensions("min-height", "invalid");
    assert_eq!(
        style.taffy_box_overrides.block_size[1],
        Some(CssLength::Percent(0.25))
    );

    style.apply_dimensions("max-height", "75%");
    style.apply_dimensions("max-height", "invalid");
    assert_eq!(
        style.taffy_box_overrides.block_size[2],
        Some(CssLength::Percent(0.75))
    );
}

#[test]
fn unresolved_maximum_percentage_replaces_an_earlier_px_maximum() {
    let mut style = CssStyle::browser_default();
    style.apply_dimensions("max-height", "40px");
    style.apply_dimensions("max-height", "50%");

    assert_eq!(style.max_height, None);
    assert_eq!(
        style.taffy_box_overrides.block_size[2],
        Some(CssLength::Percent(0.5))
    );
}
