use super::super::html_browser::HtmlBrowserViewport;
use super::constants::BORDER_RADIUS_CORNER_COUNT;
use super::layout::{ContainingBlock, HtmlLayoutRenderer};
use super::style::{CssPosition, CssStyle};
use super::types::{DetailsContext, LayoutContext, OverflowClip};
use std::rc::Rc;

#[path = "layout_container_children.rs"]
mod children;
#[path = "layout_container_containing_block.rs"]
mod containing_block;
#[path = "layout_container_measurement.rs"]
mod measurement;
#[path = "layout_container_paint.rs"]
mod paint;
#[cfg(test)]
use paint::overflow_clip_applies_to;

#[path = "layout_container_helpers.rs"]
mod helpers;
#[path = "layout_multicolumn.rs"]
mod multicolumn;
#[path = "layout_container_tests.rs"]
#[cfg(test)]
mod tests;
#[path = "layout_container_vertical.rs"]
mod vertical;

use super::super::html_document::HtmlDocumentNode;
use helpers::{
    ContainerGeometry, accept_flow_result, container_flow_bottom, container_geometry,
    container_height, container_padding_box, inline_container_width, used_border_box_geometry,
};

pub(super) fn horizontal_box_geometry(x: f32, width: f32, style: &CssStyle) -> (f32, f32) {
    helpers::horizontal_box_geometry(x, width, style)
}

impl HtmlLayoutRenderer {
    pub(super) fn render_container(
        &mut self,
        children: &[HtmlDocumentNode],
        x: f32,
        y: f32,
        width: f32,
        style: &CssStyle,
        details: DetailsContext,
    ) -> f32 {
        self.render_container_with_list_markers(
            children,
            LayoutContext::new(x, y, width, style, details),
            None,
        )
    }

    pub(super) fn render_list_container(
        &mut self,
        children: &[HtmlDocumentNode],
        layout: LayoutContext<'_>,
        ordered: bool,
    ) -> f32 {
        self.render_container_with_list_markers(children, layout, Some(ordered))
    }

    fn render_flow_container(
        &mut self,
        children: &[HtmlDocumentNode],
        layout: LayoutContext<'_>,
        ordered_list: Option<bool>,
    ) -> f32 {
        let geometry = self.container_geometry_for_layout(children, layout);
        let box_start = self.svg.len();
        let descendant_box_start = self.element_boxes.len();
        let bottom = self.render_container_content(children, &geometry, layout, ordered_list);
        let height = self.container_height_for_layout(bottom, &geometry, layout);
        self.finish_container_paint(
            box_start,
            descendant_box_start,
            &geometry,
            height,
            layout.style,
        );
        container_flow_bottom(&geometry, height, layout)
    }

    fn container_geometry_for_layout(
        &self,
        children: &[HtmlDocumentNode],
        layout: LayoutContext<'_>,
    ) -> ContainerGeometry {
        layout.used_border_box.map_or_else(
            || {
                let width = inline_container_width(children, layout.width, layout.style);
                container_geometry(layout.x, layout.y, width, layout.style)
            },
            used_border_box_geometry,
        )
    }

    fn container_height_for_layout(
        &self,
        bottom: f32,
        geometry: &ContainerGeometry,
        layout: LayoutContext<'_>,
    ) -> f32 {
        layout.used_border_box.map_or_else(
            || self.resolve_container_height(bottom, geometry.start, layout.style),
            |used| used.height,
        )
    }

    fn render_container_content(
        &mut self,
        children: &[HtmlDocumentNode],
        geometry: &ContainerGeometry,
        layout: LayoutContext<'_>,
        ordered_list: Option<bool>,
    ) -> f32 {
        let style = layout.style;
        let details = layout.details;
        let containing_block = match layout.used_border_box {
            Some(used) => self.used_container_containing_block(used, style),
            None => self.resolve_container_containing_block(children, geometry, style, details),
        };
        if let Some(block) = containing_block {
            self.push_containing_block(block);
        }
        let bottom = self.render_container_children_with_vertical_scope(
            children,
            geometry,
            layout,
            ordered_list,
        );
        if containing_block.is_some() {
            self.pop_containing_block();
        }
        bottom
    }

    fn finish_container_paint(
        &mut self,
        box_start: usize,
        descendant_box_start: usize,
        geometry: &ContainerGeometry,
        height: f32,
        style: &CssStyle,
    ) {
        self.record_overflow_clip(descendant_box_start, geometry, height, style);
        self.paint_container_box(box_start, box_start, geometry, height, style);
    }

    fn resolve_container_height(&self, bottom: f32, start: f32, style: &CssStyle) -> f32 {
        let trailing_margin = self
            .ownership
            .trailing_child_margins
            .last()
            .copied()
            .unwrap_or(0.0);
        container_height(bottom - trailing_margin, start, style)
    }

    fn render_container_children(
        &mut self,
        children: &[HtmlDocumentNode],
        geometry: &ContainerGeometry,
        style: &CssStyle,
        details: DetailsContext,
        ordered_list: Option<bool>,
        static_flow_offset: (f32, f32),
    ) -> f32 {
        let mut child_style = style.clone();
        let available_height = style.children_height();
        child_style.percentage_height_basis = available_height;
        let result = self.render_container_child_layout(
            children,
            geometry,
            style,
            children::ChildFlowOptions {
                style: &child_style,
                details,
                available_height,
                ordered_list,
                static_flow_offset,
            },
        );
        accept_flow_result(&mut self.layout_error, result, geometry.start)
    }
}

#[cfg(test)]
#[path = "layout_container_container_contract_tests.rs"]
mod container_contract_tests;
