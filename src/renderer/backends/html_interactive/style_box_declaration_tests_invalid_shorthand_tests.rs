use super::*;

#[test]
fn apply_padding_property_keeps_each_edge_with_shorthand_and_invalid_value() {
    let mut style = CssStyle::browser_default();
    style.padding_top = PADDING_TOP_DEFAULT;
    style.padding_right = PADDING_RIGHT_DEFAULT;
    style.padding_bottom = PADDING_BOTTOM_DEFAULT;
    style.padding_left = PADDING_LEFT_DEFAULT;
    style.apply_padding_property("padding", "8px 9px");
    assert_eq!(
        [
            style.padding_top,
            style.padding_right,
            style.padding_bottom,
            style.padding_left
        ],
        [8.0, 9.0, 8.0, 9.0]
    );

    style.apply_padding_property("padding", "1px 2px 3px 4px 5px");
    assert_eq!(
        [
            style.padding_top,
            style.padding_right,
            style.padding_bottom,
            style.padding_left
        ],
        [8.0, 9.0, 8.0, 9.0]
    );
}

#[test]
fn padding_cascade_ignores_invalid_shorthand_and_longhand_without_losing_provenance() {
    let parent = CssStyle::browser_default();
    let attributes = [(
        "style".to_string(),
        "padding:10% 12px; padding-left:25%; padding:invalid; padding-right:invalid".to_string(),
    )];
    let style = CssStyle::from_attributes(&attributes, &parent);

    assert_eq!(style.padding_top, 0.0);
    assert_eq!(style.padding_right, 12.0);
    assert_eq!(style.padding_bottom, 0.0);
    assert_eq!(style.padding_left, 12.0);
    assert_eq!(
        style.taffy_box_overrides.padding,
        [
            Some(CssLength::Percent(0.1)),
            None,
            Some(CssLength::Percent(0.1)),
            Some(CssLength::Percent(0.25)),
        ]
    );
}

#[test]
fn valid_padding_shorthand_replaces_percentage_provenance_after_invalid_declaration() {
    let parent = CssStyle::browser_default();
    let attributes = [(
        "style".to_string(),
        "padding:10%; padding:invalid; padding:12px".to_string(),
    )];
    let style = CssStyle::from_attributes(&attributes, &parent);

    assert_eq!(
        [
            style.padding_top,
            style.padding_right,
            style.padding_bottom,
            style.padding_left,
        ],
        [12.0; 4]
    );
    assert_eq!(style.taffy_box_overrides.padding, [None; 4]);
}

#[test]
fn apply_padding_property_drops_unknown_name_unmodified() {
    let mut style = CssStyle::browser_default();
    style.padding_left = PADDING_LEFT_DEFAULT;
    style.apply_padding_property("padding-inline", "4px");
    assert_eq!(style.padding_left, PADDING_LEFT_DEFAULT);
}

#[test]
fn apply_margin_property_drops_unknown_name_unmodified() {
    let mut style = CssStyle::browser_default();
    style.margin_top = 9.0;
    style.apply_margin_property("margin-inline", "4px");
    assert_eq!(style.margin_top, 9.0);
}

#[test]
fn apply_margin_property_sets_each_edge_and_ignores_invalid_shorthand() {
    let mut style = CssStyle::browser_default();
    style.apply_margin_property("margin", "1px 2px 3px 4px");
    assert_eq!(
        [
            style.margin_top,
            style.margin_right,
            style.margin_bottom,
            style.margin_left
        ],
        [1.0, 2.0, 3.0, 4.0]
    );

    style.apply_margin_property("margin", "1px 2px 3px 4px 5px");
    assert_eq!(
        [
            style.margin_top,
            style.margin_right,
            style.margin_bottom,
            style.margin_left
        ],
        [1.0, 2.0, 3.0, 4.0]
    );
}

#[test]
fn border_width_shorthand_ignores_invalid_component_count() {
    let mut style = CssStyle::browser_default();
    style.border_width = BORDER_WIDTH_INVALID_COMPONENT;

    style.apply_box_property("border-width", "1px 2px 3px 4px 5px");

    assert_eq!(style.border_width, BORDER_WIDTH_INVALID_COMPONENT);
}

#[test]
fn border_side_width_accepts_lengths_and_ignores_invalid_values() {
    let mut style = CssStyle::browser_default();
    style.apply_box_property("border-left-width", "7px");
    assert_eq!(style.border_left_width, Some(BORDER_LEFT_WIDTH));

    style.apply_box_property("border-left-width", "invalid");
    assert_eq!(style.border_left_width, Some(BORDER_LEFT_WIDTH));
}
