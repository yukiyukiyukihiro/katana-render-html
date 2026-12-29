use super::{
    CssGridTrack, CssGridTrackBreadth, CssStyle, HtmlDocumentNode, distribute_fraction_space,
    grid_breadth_width, intrinsic_track_widths,
};

#[test]
fn minmax_min_content_uses_intrinsic_word_width() {
    let node = HtmlDocumentNode::Text("longest short".to_string());
    let style = CssStyle::browser_default();
    let track = CssGridTrack::MinMax {
        min: CssGridTrackBreadth::MinContent,
        max: CssGridTrackBreadth::Fraction(1.0),
    };
    let widths = intrinsic_track_widths(&[&node], &[style], &[track], 1);
    assert!(widths[0] > super::MIN_LAYOUT_WIDTH);
}

#[test]
fn fraction_distribution_handles_zero_and_constrained_tracks() {
    let mut zero = [0.0];
    distribute_fraction_space(&[Some(0.0)], &mut zero, 100.0);
    assert_eq!(zero, [0.0]);
    let mut constrained = [80.0, 0.0];
    distribute_fraction_space(&[Some(1.0), Some(1.0)], &mut constrained, 100.0);
    assert_eq!(constrained, [80.0, 20.0]);
}

#[test]
fn grid_breadth_resolves_percent_intrinsic_and_fraction_values() {
    assert_eq!(
        grid_breadth_width(CssGridTrackBreadth::Percent(0.25), 40.0, 200.0),
        50.0
    );
    assert_eq!(
        grid_breadth_width(CssGridTrackBreadth::MaxContent, 40.0, 200.0),
        40.0
    );
    assert_eq!(
        grid_breadth_width(CssGridTrackBreadth::Fraction(1.0), 40.0, 200.0),
        0.0
    );
}
