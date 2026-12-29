use super::super::html_document::HtmlDocumentNode;
use super::constants::MIN_LAYOUT_WIDTH;
use super::layout_flow_axis::logical_flex_direction;
use super::layout_grid_measure::grid_track_widths;
use super::style::{CssBoxSizing, CssPosition, CssStyle};
use taffy::geometry::{Rect, Size};
use taffy::prelude::{Display, Style};
use taffy::style_helpers::{auto, length};

#[path = "layout_flow_auto_min.rs"]
mod auto_min;
#[path = "layout_flow_cross_size.rs"]
mod cross_size;
#[path = "layout_intrinsic.rs"]
mod intrinsic;
#[path = "layout_flow_leaf_size.rs"]
mod leaf_size;
pub(super) use auto_min::automatic_row_min_width;

pub(super) use intrinsic::{
    intrinsic_text_width, longest_unbreakable_width, min_content_text_width,
};
use leaf_size::{
    initial_leaf_flex_basis, initial_leaf_height, initial_leaf_minimum_height,
    initial_leaf_minimum_width, initial_leaf_width, leaf_minimum_height,
    resolved_leaf_content_height,
};

pub(super) fn leaf_style(style: CssStyle, width: f32, height: f32, available_width: f32) -> Style {
    Style {
        display: Display::Block,
        position: flow_position(style.position),
        box_sizing: flow_box_sizing(style.box_sizing),
        size: Size {
            width: initial_leaf_width(&style, width),
            height: initial_leaf_height(&style, height),
        },
        padding: style.taffy_padding(),
        border: leaf_border(&style),
        margin: style.taffy_margin(),
        min_size: Size {
            width: initial_leaf_minimum_width(&style, available_width),
            height: initial_leaf_minimum_height(&style, height),
        },
        flex_grow: style.flex_grow,
        flex_shrink: style.flex_shrink,
        flex_basis: initial_leaf_flex_basis(&style, available_width),
        ..Style::default()
    }
}

fn flow_position(position: CssPosition) -> taffy::style::Position {
    match position {
        CssPosition::Absolute | CssPosition::Fixed => taffy::style::Position::Absolute,
        CssPosition::Static | CssPosition::Relative | CssPosition::Sticky => {
            taffy::style::Position::Relative
        }
    }
}

fn flow_box_sizing(box_sizing: CssBoxSizing) -> taffy::style::BoxSizing {
    match box_sizing {
        CssBoxSizing::ContentBox => taffy::style::BoxSizing::ContentBox,
        CssBoxSizing::BorderBox => taffy::style::BoxSizing::BorderBox,
    }
}

pub(super) fn leaf_style_for_flow(
    style: CssStyle,
    width: f32,
    height: f32,
    available_width: f32,
    parent: &CssStyle,
    automatic_min_width: Option<f32>,
) -> Style {
    let auto_height = style.height.is_none()
        && parent.display == Display::Flex
        && matches!(
            logical_flex_direction(parent),
            taffy::style::FlexDirection::Row | taffy::style::FlexDirection::RowReverse
        )
        && matches!(
            parent.align_items,
            None | Some(taffy::style::AlignItems::STRETCH | taffy::style::AlignItems::NORMAL)
        );
    let mut leaf = leaf_style(style, width, height, available_width);
    if let Some(min_width) = automatic_min_width {
        leaf.min_size.width = length(min_width);
    }
    if auto_height {
        leaf.size.height = auto();
    }
    leaf
}

fn leaf_border(style: &CssStyle) -> Rect<taffy::style::LengthPercentage> {
    Rect {
        left: length(style.border_left_width()),
        right: length(style.border_right_width()),
        top: length(style.border_top_width()),
        bottom: length(style.border_bottom_width()),
    }
}

pub(super) fn assign_leaf_height(style: &mut Style, css_style: &CssStyle, height: f32) {
    style.size.height = length(resolved_leaf_content_height(css_style, height));
    style.min_size.height = length(resolved_leaf_content_height(
        css_style,
        leaf_minimum_height(css_style, height),
    ));
}

pub(super) fn item_style(
    node: &HtmlDocumentNode,
    inherited: &CssStyle,
    _width: f32,
    _count: usize,
) -> CssStyle {
    match node {
        HtmlDocumentNode::Element {
            tag,
            attributes,
            children,
            ..
        } => {
            let mut style = CssStyle::from_element(tag, attributes, inherited);
            style.resolve_min_content_width(children);
            style.resolve_text_line_height(children);
            style
        }
        HtmlDocumentNode::Text(_) => inherited.inherited_text_style(),
    }
}

pub(super) fn measured_widths(
    nodes: &[&HtmlDocumentNode],
    styles: &[CssStyle],
    width: f32,
    parent: &CssStyle,
) -> Vec<f32> {
    if stretches_flex_columns(parent) {
        return cross_size::stretched_column_widths(styles, width);
    }
    if parent.display != Display::Grid {
        return cross_size::non_grid_measured_widths(nodes, styles, width, parent);
    }

    let track_widths = grid_track_widths(nodes, styles, width, parent);
    styles
        .iter()
        .enumerate()
        .map(|(index, style)| {
            let measured = style
                .explicit_width(width)
                .unwrap_or(track_widths[index % track_widths.len()])
                .min(width);
            cross_size::enforce_min_width(style, measured, width).max(MIN_LAYOUT_WIDTH)
        })
        .collect()
}

fn stretches_flex_columns(style: &CssStyle) -> bool {
    style.display == Display::Flex
        && matches!(
            logical_flex_direction(style),
            taffy::style::FlexDirection::Column | taffy::style::FlexDirection::ColumnReverse
        )
        && matches!(
            style.align_items,
            None | Some(taffy::style::AlignItems::STRETCH | taffy::style::AlignItems::NORMAL)
        )
}

#[cfg(test)]
fn find_tag<'a>(node: &'a HtmlDocumentNode, expected: &str) -> Option<&'a HtmlDocumentNode> {
    match node {
        HtmlDocumentNode::Element { tag, children, .. } => {
            if tag == expected {
                return Some(node);
            }
            children.iter().find_map(|child| find_tag(child, expected))
        }
        HtmlDocumentNode::Text(_) => None,
    }
}

#[cfg(test)]
#[path = "tests/html_flex_cross_size.rs"]
mod html_flex_cross_size;

#[cfg(test)]
#[path = "layout_flow_measure_tests.rs"]
mod tests;
