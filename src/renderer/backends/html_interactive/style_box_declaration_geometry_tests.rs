const BOX_SIDES: usize = 4;

use super::MarginValue;
use super::expand_box_values;
use super::expand_margin_values;
use super::{BoxSide, CssLength, CssStyle, CssTaffyLengthAuto};

type BoxShorthandCase<'a> = (&'a [i32], Option<[i32; BOX_SIDES]>);

#[test]
fn percentage_padding_keeps_taffy_overrides() {
    let mut style = CssStyle::browser_default();
    assert!(style.apply_padding("10% 20%"));
    assert_eq!(
        style.taffy_box_overrides.padding[0],
        Some(CssLength::Percent(0.1))
    );
    assert!(style.apply_padding_side(BoxSide::Right, "25%"));
    assert_eq!(
        style.taffy_box_overrides.padding[1],
        Some(CssLength::Percent(0.25))
    );
    assert!(!style.apply_padding_side(BoxSide::Bottom, "invalid"));
}

#[test]
fn percentage_margin_keeps_taffy_overrides() {
    let mut style = CssStyle::browser_default();
    style.apply_margin_property("margin", "auto 10%");
    assert!(style.margin_top_auto);
    assert_eq!(
        style.taffy_box_overrides.margin[1],
        Some(CssTaffyLengthAuto::Length(CssLength::Percent(0.1)))
    );
    style.apply_margin_property("margin-left", "25%");
    assert_eq!(
        style.taffy_box_overrides.margin[3],
        Some(CssTaffyLengthAuto::Length(CssLength::Percent(0.25)))
    );
    style.apply_margin_property("margin", "auto 2px 10%");
    assert!(style.margin_top_auto);
    assert_eq!(style.margin_right, 2.0);
    assert_eq!(style.margin_left, 2.0);
}

#[test]
fn box_shorthand_expands_zero_through_five_values() {
    let cases: [BoxShorthandCase<'_>; 6] = [
        (&[], None),
        (&[1], Some([1, 1, 1, 1])),
        (&[1, 2], Some([1, 2, 1, 2])),
        (&[1, 2, 3], Some([1, 2, 3, 2])),
        (&[1, 2, 3, 4], Some([1, 2, 3, 4])),
        (&[1, 2, 3, 4, 5], None),
    ];
    for (values, expected) in cases {
        assert_eq!(expand_box_values(values), expected);
    }
}

fn margin(length: f32) -> MarginValue {
    MarginValue {
        length,
        auto: false,
    }
}

fn must_expand(values: Vec<MarginValue>) -> [MarginValue; BOX_SIDES] {
    let expanded = expand_margin_values(values);
    assert!(expanded.is_some());
    let mut values = expanded.into_iter().collect::<Vec<_>>();
    values.remove(0)
}

#[test]
fn two_value_shorthand_expands_to_horizontal_and_vertical_pairs() {
    let resolved = must_expand(vec![margin(1.0), margin(2.0)]);

    assert_eq!(resolved[0].length, 1.0);
    assert_eq!(resolved[1].length, 2.0);
    assert_eq!(resolved[2].length, 1.0);
    assert_eq!(resolved[3].length, 2.0);
    assert!(!resolved[0].auto && !resolved[1].auto && !resolved[2].auto && !resolved[3].auto);
}

#[test]
fn three_value_shorthand_expands_to_top_horizontal_and_bottom() {
    let resolved = must_expand(vec![margin(1.0), margin(2.0), margin(3.0)]);

    assert_eq!(resolved[0].length, 1.0);
    assert_eq!(resolved[1].length, 2.0);
    assert_eq!(resolved[2].length, 3.0);
    assert_eq!(resolved[3].length, 2.0);
    assert!(!resolved[0].auto && !resolved[1].auto && !resolved[2].auto && !resolved[3].auto);
}

#[test]
fn applies_margin_shorthand_to_all_sides_when_single_value_is_given() {
    let resolved = must_expand(vec![margin(5.0)]);

    assert_eq!(resolved[0].length, 5.0);
    assert_eq!(resolved[1].length, 5.0);
    assert_eq!(resolved[2].length, 5.0);
    assert_eq!(resolved[3].length, 5.0);
    assert!(!resolved[0].auto && !resolved[1].auto && !resolved[2].auto && !resolved[3].auto);
}
