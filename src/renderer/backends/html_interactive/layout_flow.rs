use super::super::html_document::HtmlDocumentNode;
use super::layout::HtmlLayoutRenderer;
use super::types::LayoutContext;
use taffy::prelude::{Display, TaffyTree};

#[path = "layout_flow_compute.rs"]
mod compute;
#[path = "layout_flow_list.rs"]
mod list;
#[path = "layout_flow_partition.rs"]
mod partition;
#[path = "layout_flow_positioned.rs"]
mod positioned;
#[cfg(test)]
#[path = "layout_flow_sticky_absolute_tests.rs"]
mod sticky_absolute_tests;
#[cfg(test)]
#[path = "layout_flow_sticky_tests.rs"]
mod sticky_tests;

use compute::{compute_flow_layout, compute_root_layout};
pub(super) use list::ListItemMarker;
use partition::{FlowItem, FlowItemPartition, partition_flow_items};

struct PartitionedFlowTree<'a> {
    tree: TaffyTree<()>,
    nodes: Vec<taffy::tree::NodeId>,
    positioned_nodes: Vec<taffy::tree::NodeId>,
    in_flow_nodes: Vec<&'a HtmlDocumentNode>,
    root: taffy::tree::NodeId,
}

struct PartitionedFlowNodes<'a> {
    nodes: Vec<taffy::tree::NodeId>,
    positioned_nodes: Vec<taffy::tree::NodeId>,
    in_flow_nodes: Vec<&'a HtmlDocumentNode>,
}

impl HtmlLayoutRenderer {
    pub(super) fn render_flow_children(
        &mut self,
        children: &[HtmlDocumentNode],
        layout: LayoutContext<'_>,
        available_height: Option<f32>,
    ) -> Result<f32, String> {
        match layout.style.display {
            Display::Flex | Display::Grid => {
                self.render_taffy_flow(children, layout, available_height, None)
            }
            Display::Block | Display::FlowRoot => {
                Ok(self.render_nodes_with_static_flow_offset(children, layout))
            }
            Display::None => Ok(layout.y),
        }
    }

    fn render_taffy_flow(
        &mut self,
        children: &[HtmlDocumentNode],
        layout: LayoutContext<'_>,
        available_height: Option<f32>,
        list_markers: Option<bool>,
    ) -> Result<f32, String> {
        let width = layout.width;
        let (style, details) = (layout.style, layout.details);
        let list_mode = list_markers.is_some();
        let items = partition_flow_items(children, style, list_markers);
        self.build_partitioned_flow_tree(&items, width, style, details, list_mode, available_height)
            .and_then(|mut flow_tree| {
                self.paint_partitioned_flow_tree(
                    &mut flow_tree,
                    &items,
                    layout,
                    available_height,
                    list_mode,
                )
            })
    }

    fn paint_partitioned_flow_tree(
        &mut self,
        flow_tree: &mut PartitionedFlowTree<'_>,
        items: &FlowItemPartition<'_>,
        layout: LayoutContext<'_>,
        available_height: Option<f32>,
        list_mode: bool,
    ) -> Result<f32, String> {
        self.remeasure_flow_heights(
            &mut flow_tree.tree,
            &flow_tree.nodes,
            &flow_tree.in_flow_nodes,
            layout,
            list_mode,
        )
        .and_then(|()| {
            compute_root_layout(
                &mut flow_tree.tree,
                flow_tree.root,
                layout.width,
                available_height,
            )
        })
        .map(|()| self.paint_computed_flow_items(flow_tree, items, layout))
    }

    fn paint_computed_flow_items(
        &mut self,
        flow_tree: &PartitionedFlowTree<'_>,
        items: &FlowItemPartition<'_>,
        layout: LayoutContext<'_>,
    ) -> f32 {
        let bottom =
            self.paint_flow_items(&flow_tree.tree, &flow_tree.nodes, &items.in_flow, layout);
        self.paint_positioned_flow_items(
            &flow_tree.tree,
            &flow_tree.positioned_nodes,
            &items.positioned,
            layout,
        );
        bottom
    }

    fn build_partitioned_flow_tree<'a>(
        &mut self,
        items: &'a FlowItemPartition<'a>,
        width: f32,
        style: &super::style::CssStyle,
        details: super::types::DetailsContext,
        list_mode: bool,
        available_height: Option<f32>,
    ) -> Result<PartitionedFlowTree<'a>, String> {
        let mut tree = TaffyTree::<()>::new();
        tree.disable_rounding();
        let nodes =
            self.build_partitioned_flow_nodes(&mut tree, items, width, style, details, list_mode)?;
        let mut all_nodes = nodes.nodes.clone();
        all_nodes.extend_from_slice(&nodes.positioned_nodes);
        let root = compute_flow_layout(&mut tree, &all_nodes, style, width, available_height)?;
        Ok(PartitionedFlowTree {
            tree,
            nodes: nodes.nodes,
            positioned_nodes: nodes.positioned_nodes,
            in_flow_nodes: nodes.in_flow_nodes,
            root,
        })
    }

    fn build_partitioned_flow_nodes<'a>(
        &mut self,
        tree: &mut TaffyTree<()>,
        items: &'a FlowItemPartition<'a>,
        width: f32,
        style: &super::style::CssStyle,
        details: super::types::DetailsContext,
        list_mode: bool,
    ) -> Result<PartitionedFlowNodes<'a>, String> {
        let in_flow_nodes = flow_item_nodes(&items.in_flow);
        let positioned_items = flow_item_nodes(&items.positioned);
        let nodes =
            self.build_flow_nodes(tree, &in_flow_nodes, width, style, details, list_mode)?;
        let positioned_nodes =
            self.build_flow_nodes(tree, &positioned_items, width, style, details, list_mode)?;
        Ok(PartitionedFlowNodes {
            nodes,
            positioned_nodes,
            in_flow_nodes,
        })
    }
}

fn flow_item_nodes<'a>(items: &'a [FlowItem<'a>]) -> Vec<&'a HtmlDocumentNode> {
    items.iter().map(|item| item.node).collect()
}

#[cfg(test)]
#[path = "layout_flow_flex_grid_margin_tests.rs"]
mod flex_grid_margin_tests;
#[cfg(test)]
#[path = "layout_flow_mixed_margin_tests.rs"]
mod mixed_margin_tests;
#[cfg(test)]
#[path = "layout_flow_partition_tests.rs"]
mod partition_tests;

#[cfg(test)]
#[path = "layout_flow_tests.rs"]
mod tests;
