use super::{
    CssLength, CssPosition, CssTaffyLengthAuto, block_dimension, block_length_percentage_auto,
    dimension, margin, padding, position,
};
use crate::renderer::backends::html_interactive::style::CssStyle;
use taffy::style::{
    BoxSizing, ExpandedDimension, ExpandedLengthPercentage, ExpandedLengthPercentageAuto, Position,
    Style,
};
use taffy::style::{Dimension, LengthPercentage, LengthPercentageAuto};

fn assert_positioned_core(taffy: &Style) {
    assert_eq!(taffy.position, Position::Absolute);
    assert_eq!(taffy.box_sizing, BoxSizing::ContentBox);
    assert_eq!(
        taffy.inset.top.expand(),
        ExpandedLengthPercentageAuto::Percent(0.1)
    );
    assert_eq!(
        taffy.inset.right.expand(),
        ExpandedLengthPercentageAuto::Length(12.0)
    );
    assert_eq!(
        taffy.inset.bottom.expand(),
        ExpandedLengthPercentageAuto::Auto
    );
    assert_eq!(
        taffy.inset.left.expand(),
        ExpandedLengthPercentageAuto::Percent(0.25)
    );
    assert_eq!(taffy.size.width.expand(), ExpandedDimension::Percent(0.5));
    assert_eq!(
        taffy.min_size.width.expand(),
        ExpandedLengthPercentageAuto::Percent(0.2)
    );
    assert_eq!(
        taffy.max_size.width.expand(),
        ExpandedLengthPercentageAuto::Percent(0.8)
    );
}

fn assert_supported_margin(taffy: &Style) {
    assert_eq!(
        taffy.margin.top.expand(),
        ExpandedLengthPercentageAuto::Length(1.0)
    );
    assert_eq!(
        taffy.margin.right.expand(),
        ExpandedLengthPercentageAuto::Auto
    );
    assert_eq!(
        taffy.margin.bottom.expand(),
        ExpandedLengthPercentageAuto::Percent(0.03)
    );
    assert_eq!(
        taffy.margin.left.expand(),
        ExpandedLengthPercentageAuto::Length(4.0)
    );
}

fn assert_overridden_margin(taffy: &Style) {
    assert_eq!(
        taffy.margin.top.expand(),
        ExpandedLengthPercentageAuto::Percent(0.05)
    );
    assert_eq!(
        taffy.margin.right.expand(),
        ExpandedLengthPercentageAuto::Length(7.0)
    );
    assert_eq!(
        taffy.margin.bottom.expand(),
        ExpandedLengthPercentageAuto::Percent(0.05)
    );
    assert_eq!(
        taffy.margin.left.expand(),
        ExpandedLengthPercentageAuto::Percent(0.05)
    );
}

#[test]
fn taffy_bridge_preserves_positions_and_explicit_lengths() {
    assert_eq!(position(CssPosition::Relative), Position::Relative);
    assert_eq!(position(CssPosition::Sticky), Position::Sticky);
    assert_eq!(dimension(None, true), Dimension::min_content());
    assert_eq!(
        block_dimension(Some(CssLength::Px(12.0)), None),
        Dimension::length(12.0)
    );
    assert_eq!(
        block_length_percentage_auto(Some(CssLength::Px(12.0)), None),
        LengthPercentageAuto::length(12.0)
    );
    assert_eq!(
        margin(Some(CssTaffyLengthAuto::Auto), 5.0, false),
        LengthPercentageAuto::auto()
    );
    assert_eq!(
        padding(Some(CssLength::Px(7.0)), 5.0),
        LengthPercentage::length(7.0)
    );
}

#[path = "style_taffy_bridge_preserves_supported_tests.rs"]
mod preserves_supported;
