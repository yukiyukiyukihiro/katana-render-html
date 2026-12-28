use super::super::CssLength;
use super::CssStyle;

#[test]
fn oversized_absolute_radius_scales_both_axes_while_percentage_stays_elliptical() {
    let mut style = CssStyle::browser_default();
    style.border_radius = CssLength::Px(999.0);
    assert_eq!(style.resolved_border_radius(80.0, 26.0), (13.0, 13.0));
    style.border_radius = CssLength::Percent(0.5);
    assert_eq!(style.resolved_border_radius(80.0, 26.0), (40.0, 13.0));
}

#[test]
fn explicit_and_automatic_widths_are_clamped_by_min_width() {
    let mut style = CssStyle::browser_default();
    style.width = Some(CssLength::Px(20.0));
    style.min_width = Some(CssLength::Px(40.0));

    assert_eq!(style.explicit_width(100.0), Some(40.0));

    style.width = None;
    assert_eq!(style.box_width(30.0), 40.0);
}
