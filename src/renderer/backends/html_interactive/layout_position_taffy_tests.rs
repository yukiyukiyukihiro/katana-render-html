const CONTAINER_WIDTH: f32 = 200.0;
const HORIZONTAL_INSET: f32 = 0.1;
const BOX_HEIGHT: f32 = 20.0;
const VERTICAL_INSET: f32 = 0.05;

use super::*;
use taffy::prelude::Position;
use taffy::style_helpers::{auto, length, percent};

fn intrinsic(min_content: f32, max_content: f32) -> PositionedIntrinsicWidths {
    PositionedIntrinsicWidths {
        min_content,
        max_content,
    }
}

#[test]
fn right_inset_auto_width_uses_measured_content() {
    let cb = ContainingBlock {
        owner_node_id: None,
        x: 10.0,
        y: 0.0,
        width: 500.0,
        height: 100.0,
        establishes_fixed_containing_block: false,
    };
    let style = Style {
        display: Display::Block,
        position: Position::Absolute,
        inset: taffy::geometry::Rect {
            left: auto(),
            right: length(50.0),
            top: auto(),
            bottom: auto(),
        },
        ..Style::default()
    };
    assert_eq!(
        positioned_leaf(style, cb, intrinsic(120.0, 120.0),),
        Some((340.0, 120.0))
    );
}

#[test]
fn projected_layout_keeps_percentage_padding_and_margin() {
    let cb = ContainingBlock {
        owner_node_id: None,
        x: 0.0,
        y: 0.0,
        width: 200.0,
        height: 100.0,
        establishes_fixed_containing_block: false,
    };
    let style = Style {
        display: Display::Block,
        position: Position::Absolute,
        padding: taffy::geometry::Rect::<taffy::style::LengthPercentage> {
            left: taffy::style_helpers::percent(0.1),
            right: taffy::style_helpers::percent(0.1),
            top: taffy::style_helpers::percent(0.1),
            bottom: taffy::style_helpers::percent(0.1),
        },
        margin: taffy::geometry::Rect::<taffy::style::LengthPercentageAuto> {
            left: taffy::style_helpers::percent(0.05),
            right: taffy::style_helpers::percent(0.05),
            top: taffy::style_helpers::percent(0.05),
            bottom: taffy::style_helpers::percent(0.05),
        },
        ..Style::default()
    };
    let layout = positioned_leaf_layout(style, cb, intrinsic(0.0, 0.0));
    assert_eq!(layout.map(|layout| layout.padding.left), Some(20.0));
    assert_eq!(layout.map(|layout| layout.margin.left), Some(10.0));
}

#[test]
fn explicit_width_distributes_opposing_auto_margins() {
    let layout = positioned_leaf_layout(
        explicit_width_auto_margin_style(),
        positioned_containing_block(),
        intrinsic(0.0, 0.0),
    );
    assert_eq!(layout.map(|layout| layout.x), Some(50.0));
    assert_eq!(layout.map(|layout| layout.y), Some(20.0));
    assert_eq!(layout.map(|layout| layout.margin.left), Some(30.0));
}

fn positioned_containing_block() -> ContainingBlock {
    ContainingBlock {
        owner_node_id: None,
        x: 0.0,
        y: 0.0,
        width: CONTAINER_WIDTH,
        height: 100.0,
        establishes_fixed_containing_block: false,
    }
}

fn explicit_width_auto_margin_style() -> Style {
    Style {
        display: Display::Block,
        position: Position::Absolute,
        inset: taffy::geometry::Rect {
            left: percent(HORIZONTAL_INSET),
            right: percent(HORIZONTAL_INSET),
            top: percent(HORIZONTAL_INSET),
            bottom: auto(),
        },
        size: Size {
            width: length(100.0),
            height: length(BOX_HEIGHT),
        },
        margin: taffy::geometry::Rect {
            left: auto(),
            right: auto(),
            top: percent(VERTICAL_INSET),
            bottom: percent(VERTICAL_INSET),
        },
        ..Style::default()
    }
}

#[test]
fn narrow_available_width_uses_the_shrink_to_fit_range() {
    let measured = positioned_measure(
        Size {
            width: None,
            height: Some(20.0),
        },
        Size {
            width: AvailableSpace::Definite(80.0),
            height: AvailableSpace::Definite(100.0),
        },
        Some(&mut intrinsic(40.0, 160.0)),
    );

    assert_eq!(measured.width, 80.0);
    assert_eq!(measured.height, 20.0);
}

#[test]
fn long_unbreakable_word_keeps_min_content_width_when_narrow() {
    let measured = positioned_measure(
        Size {
            width: None,
            height: None,
        },
        Size {
            width: AvailableSpace::Definite(80.0),
            height: AvailableSpace::MaxContent,
        },
        Some(&mut intrinsic(120.0, 200.0)),
    );

    assert_eq!(measured.width, 120.0);
}

#[test]
fn content_constraints_select_the_matching_intrinsic_width() {
    assert_eq!(
        intrinsic_width(intrinsic(40.0, 160.0), AvailableSpace::MinContent),
        40.0
    );
    assert_eq!(
        intrinsic_width(intrinsic(40.0, 160.0), AvailableSpace::MaxContent),
        160.0
    );
}
