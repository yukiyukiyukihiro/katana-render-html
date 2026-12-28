use super::ContainingBlock;
use super::intrinsic::PositionedIntrinsicWidths;
use taffy::compute::compute_leaf_layout;
use taffy::geometry::Size;
use taffy::prelude::{AvailableSpace, BoxSizing, Dimension, Display, Style, TaffyTree};
use taffy::style_helpers::length;
use taffy::tree::NodeId;

#[cfg(test)]
pub(super) fn positioned_leaf(
    style: Style,
    containing: ContainingBlock,
    intrinsic: PositionedIntrinsicWidths,
) -> Option<(f32, f32)> {
    let mut tree = TaffyTree::<PositionedIntrinsicWidths>::new();
    tree.disable_rounding();
    let leaf = tree.new_leaf_with_context(style, intrinsic).ok()?;
    let root = containing_root(&mut tree, leaf, containing)?;
    compute_positioned_layout(&mut tree, root, containing)?;
    leaf_layout(&tree, leaf, containing).map(|layout| (layout.x, layout.width))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PositionedLeafLayout {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) padding: taffy::geometry::Rect<f32>,
    pub(super) border: taffy::geometry::Rect<f32>,
    pub(super) margin: taffy::geometry::Rect<f32>,
}

pub(super) fn positioned_leaf_layout(
    style: Style,
    containing: ContainingBlock,
    intrinsic: PositionedIntrinsicWidths,
) -> Option<PositionedLeafLayout> {
    let mut tree = TaffyTree::<PositionedIntrinsicWidths>::new();
    tree.disable_rounding();
    let leaf = tree.new_leaf_with_context(style, intrinsic).ok()?;
    let root = containing_root(&mut tree, leaf, containing)?;
    compute_positioned_layout(&mut tree, root, containing)?;
    leaf_layout(&tree, leaf, containing)
}

pub(super) fn positioned_leaf_layout_with_outer_height(
    mut style: Style,
    initial: PositionedLeafLayout,
    containing: ContainingBlock,
    intrinsic: PositionedIntrinsicWidths,
    outer_height: f32,
) -> Option<PositionedLeafLayout> {
    let edge_height =
        initial.padding.top + initial.padding.bottom + initial.border.top + initial.border.bottom;
    let height = match style.box_sizing {
        BoxSizing::BorderBox => outer_height,
        BoxSizing::ContentBox => (outer_height - edge_height).max(0.0),
    };
    style.size.height = Dimension::length(height);
    positioned_leaf_layout(style, containing, intrinsic)
}

fn containing_root(
    tree: &mut TaffyTree<PositionedIntrinsicWidths>,
    leaf: NodeId,
    containing: ContainingBlock,
) -> Option<NodeId> {
    tree.new_with_children(
        Style {
            display: Display::Block,
            size: Size {
                width: length(containing.width),
                height: length(containing.height),
            },
            ..Style::default()
        },
        &[leaf],
    )
    .ok()
}

fn compute_positioned_layout(
    tree: &mut TaffyTree<PositionedIntrinsicWidths>,
    root: NodeId,
    containing: ContainingBlock,
) -> Option<()> {
    tree.compute_layout_with_measure(
        root,
        Size {
            width: AvailableSpace::Definite(containing.width),
            height: AvailableSpace::Definite(containing.height),
        },
        |inputs, _, context, style| {
            compute_leaf_layout(
                inputs,
                style,
                |_, _| 0.0,
                |known, available| positioned_measure(known, available, context),
            )
        },
    )
    .ok()
}

fn positioned_measure(
    known: Size<Option<f32>>,
    available: Size<AvailableSpace>,
    intrinsic: Option<&mut PositionedIntrinsicWidths>,
) -> Size<f32> {
    Size {
        width: known.width.unwrap_or_else(|| {
            intrinsic.map_or(0.0, |widths| intrinsic_width(*widths, available.width))
        }),
        height: known.height.unwrap_or(0.0),
    }
}

fn intrinsic_width(widths: PositionedIntrinsicWidths, available: AvailableSpace) -> f32 {
    match available {
        AvailableSpace::Definite(width) => widths.max_content.min(width.max(widths.min_content)),
        AvailableSpace::MinContent => widths.min_content,
        AvailableSpace::MaxContent => widths.max_content,
    }
}

fn leaf_layout(
    tree: &TaffyTree<PositionedIntrinsicWidths>,
    leaf: NodeId,
    containing: ContainingBlock,
) -> Option<PositionedLeafLayout> {
    let layout = tree.layout(leaf).ok()?;
    Some(PositionedLeafLayout {
        x: containing.x + layout.location.x,
        y: containing.y + layout.location.y,
        width: layout.size.width,
        height: layout.size.height,
        padding: layout.padding,
        border: layout.border,
        margin: layout.margin,
    })
}

#[cfg(test)]
#[path = "layout_position_taffy_tests.rs"]
mod tests;
