use super::super::html_document::HtmlDocumentNode;
use super::control_style::apply_disabled_select_opacity;
use super::document::attribute;
use super::layout::HtmlLayoutRenderer;
use super::layout_flow::ListItemMarker;
use super::style::{CssPosition, CssStyle};
use super::types::{DetailsContext, ElementRenderContext, LayoutContext};

pub(super) struct ElementPaintScope {
    paint_start: usize,
    element_box_start: usize,
    records_inline_fragments: bool,
    deferred_paint_start: Option<usize>,
    auto_clip_paint_order: Option<u64>,
}

#[path = "layout_element_context.rs"]
mod context;
#[path = "layout_element_box.rs"]
mod element_box;
#[path = "layout_element_hit.rs"]
mod hit;
#[path = "layout_element_margin.rs"]
mod margin;
#[path = "layout_element_style.rs"]
mod style;
#[path = "layout_element_styled.rs"]
mod styled;

pub(super) use element_box::padding_edge;
pub(super) use styled::render_styled_list_item_for_measurement;

impl HtmlLayoutRenderer {
    pub(super) fn render_node(
        &mut self,
        node: &HtmlDocumentNode,
        x: f32,
        y: f32,
        width: f32,
        inherited: &CssStyle,
        details: DetailsContext,
    ) -> f32 {
        let static_flow_offset = self.current_static_flow_offset();
        self.render_node_with_layout_context(
            node,
            LayoutContext::new(x, y, width, inherited, details)
                .with_static_flow_offset(static_flow_offset.0, static_flow_offset.1),
        )
    }

    pub(super) fn render_node_with_layout_context(
        &mut self,
        node: &HtmlDocumentNode,
        layout: LayoutContext<'_>,
    ) -> f32 {
        match node {
            HtmlDocumentNode::Text(text) => {
                self.render_text(text, layout.x, layout.y, layout.width, layout.style)
            }
            HtmlDocumentNode::Element {
                node_id,
                tag,
                attributes,
                children,
            } => self.render_element(
                ElementRenderContext {
                    node_id: *node_id,
                    tag,
                    attributes,
                    children,
                },
                layout,
            ),
        }
    }

    fn render_element(
        &mut self,
        element: ElementRenderContext<'_>,
        layout: LayoutContext<'_>,
    ) -> f32 {
        let mut style = self.element_style(element, layout.style);
        if let Some(padding) = layout.resolved_padding {
            style.apply_resolved_padding(padding);
        } else {
            style.resolve_padding_against_inline_size(layout.percentage_padding_inline_size);
        }
        style.resolve_margin_against_inline_size(layout.percentage_padding_inline_size);
        if element.tag == "select" {
            apply_disabled_select_opacity(
                &mut style,
                attribute(element.attributes, "disabled").is_some(),
            );
        }
        self.enter_collapsible_margins(element, layout.style, &mut style, layout.width);
        let scope = self.begin_element_paint_scope(element.node_id, &style);
        let bottom = self.render_positioned_or_flow_element(element, layout, &mut style);
        self.finish_element_paint_scope(scope, element.node_id, &style);
        self.ownership.trailing_child_margins.pop();
        self.ownership.leading_child_margins.pop();
        bottom
    }

    pub(super) fn render_styled_element(
        &mut self,
        element: ElementRenderContext<'_>,
        layout: LayoutContext<'_>,
    ) -> f32 {
        styled::render_styled_element(self, element, layout)
    }

    pub(super) fn render_styled_list_item_element(
        &mut self,
        element: ElementRenderContext<'_>,
        layout: LayoutContext<'_>,
        marker: ListItemMarker,
    ) -> f32 {
        styled::render_styled_list_item_element(self, element, layout, marker)
    }
}

#[path = "layout_stacking_context_tests.rs"]
#[cfg(test)]
mod stacking_context_tests;

#[path = "layout_deferred_clip_tests.rs"]
#[cfg(test)]
mod deferred_clip_tests;

#[path = "layout_paint_context_boundary_tests.rs"]
#[cfg(test)]
mod paint_context_boundary_tests;

#[path = "layout_auto_clip_tests.rs"]
#[cfg(test)]
mod auto_clip_tests;

#[path = "layout_auto_clip_parent_tests.rs"]
#[cfg(test)]
mod auto_clip_parent_tests;

#[cfg(test)]
#[path = "layout_element_tests.rs"]
mod tests;

#[path = "layout_element_paint_scope.rs"]
mod paint_scope;
