use super::super::html_document::HtmlDocumentNode;
use super::constants::{LIST_MARKER_WIDTH, MIN_LAYOUT_WIDTH};
use super::layout::HtmlLayoutRenderer;
use super::style::CssStyle;
use super::svg::{escape_xml, snap_paint_coordinate};
use super::types::{DetailsContext, LayoutContext};
use taffy::prelude::Display;

#[path = "layout_structures_flow.rs"]
mod flow;

impl HtmlLayoutRenderer {
    pub(super) fn render_rule(&mut self, x: f32, y: f32, width: f32, style: &CssStyle) -> f32 {
        let line_y = y + style.margin_top;
        let x = x + style.margin_left;
        let width = (width - style.margin_left - style.margin_right).max(MIN_LAYOUT_WIDTH);
        let top = snap_paint_coordinate(line_y);
        /* WHY: ChromiumのUA既定hrは1px inset borderの上下2pxを占める。 */
        let height = style.height.unwrap_or(2.0).max(1.0);
        let edges = [(0.0, "#9a9a9a"), (height - 1.0, "#eeeeee")];
        for (offset, default_color) in edges.into_iter().take(if height == 1.0 { 1 } else { 2 }) {
            self.svg.push_str(&format!(
                r#"<rect x="{x}" y="{}" width="{width}" height="1" fill="{}"/>"#,
                top + offset,
                escape_xml(style.border.as_deref().unwrap_or(default_color))
            ));
        }
        line_y + height + style.margin_bottom
    }

    pub(super) fn render_list(
        &mut self,
        children: &[HtmlDocumentNode],
        x: f32,
        y: f32,
        width: f32,
        style: &CssStyle,
        ordered: bool,
    ) -> f32 {
        if style.list_style_none {
            return self.render_container(children, x, y, width, style, DetailsContext::NONE);
        }
        if matches!(style.display, Display::Grid | Display::Flex) {
            return self.render_list_container(
                children,
                LayoutContext::new(x, y, width, style, DetailsContext::NONE),
                ordered,
            );
        }
        self.render_block_list(
            children,
            LayoutContext::new(x, y, width, style, DetailsContext::NONE),
            ordered,
        )
    }

    fn render_block_list(
        &mut self,
        children: &[HtmlDocumentNode],
        layout: LayoutContext<'_>,
        ordered: bool,
    ) -> f32 {
        let style = layout.style;
        let current = layout.y + style.margin_top + style.padding_top + style.border_top_width();
        let x = layout.x + style.margin_left + style.padding_left + style.border_left_width()
            - LIST_MARKER_WIDTH;
        let outer = layout.width - style.margin_left - style.margin_right;
        let width = (style.content_width(outer) + LIST_MARKER_WIDTH).max(MIN_LAYOUT_WIDTH);
        self.render_list_children(children, x, current, width, style, ordered)
            + style.padding_bottom
            + style.border_bottom_width()
            + style.margin_bottom
    }

    fn render_list_children(
        &mut self,
        children: &[HtmlDocumentNode],
        x: f32,
        mut current: f32,
        width: f32,
        style: &CssStyle,
        ordered: bool,
    ) -> f32 {
        let mut index = 1usize;
        for child in children {
            if let Some((attributes, items)) = list_item(child) {
                let mut item_style = CssStyle::from_element("li", attributes, style);
                item_style.resolve_text_line_height(items);
                current = self.render_list_item_contents(
                    items,
                    x,
                    current,
                    width,
                    &item_style,
                    Some((ordered, index)),
                );
                index += 1;
            }
        }
        current
    }

    pub(super) fn render_list_item(
        &mut self,
        children: &[HtmlDocumentNode],
        x: f32,
        y: f32,
        width: f32,
        style: &CssStyle,
    ) -> f32 {
        if style.list_style_none {
            return self.render_container(children, x, y, width, style, DetailsContext::NONE);
        }
        self.render_list_item_contents(children, x, y, width, style, Some((false, 1)))
    }

    fn render_list_item_contents(
        &mut self,
        children: &[HtmlDocumentNode],
        x: f32,
        y: f32,
        width: f32,
        style: &CssStyle,
        marker: Option<(bool, usize)>,
    ) -> f32 {
        let marker_width = self.list_marker_width(marker, x, y, style, children);
        let result = self.render_flow_children(
            children,
            LayoutContext::new(
                x + marker_width,
                y,
                (width - marker_width).max(MIN_LAYOUT_WIDTH),
                style,
                DetailsContext::NONE,
            ),
            style.children_height(),
        );
        accept_list_flow_result(&mut self.layout_error, result, y)
    }

    fn list_marker_width(
        &mut self,
        marker: Option<(bool, usize)>,
        x: f32,
        y: f32,
        style: &CssStyle,
        children: &[HtmlDocumentNode],
    ) -> f32 {
        if style.list_style_none {
            return 0.0;
        }
        if let Some((ordered, index)) = marker {
            let styled_marker = ordered.then(|| flow::list_marker_style(children, style));
            self.paint_list_marker(
                ordered,
                index,
                x,
                y,
                styled_marker.as_ref().unwrap_or(style),
            );
        }
        LIST_MARKER_WIDTH
    }
}

fn accept_list_flow_result(
    layout_error: &mut Option<String>,
    result: Result<f32, String>,
    start: f32,
) -> f32 {
    result.unwrap_or_else(|error| {
        *layout_error = Some(error);
        start
    })
}

type ListItem<'a> = (&'a [(String, String)], &'a [HtmlDocumentNode]);

fn list_item(node: &HtmlDocumentNode) -> Option<ListItem<'_>> {
    let HtmlDocumentNode::Element {
        tag,
        attributes,
        children,
        ..
    } = node
    else {
        return None;
    };
    (tag == "li").then_some((attributes, children))
}

#[cfg(test)]
#[path = "layout_structures_tests.rs"]
mod tests;
