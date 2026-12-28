use super::layout::HtmlLayoutRenderer;
use super::style::CssStyle;
use super::types::{ElementRenderContext, LayoutContext};

impl HtmlLayoutRenderer {
    pub(super) fn render_sticky_element(
        &mut self,
        element: ElementRenderContext<'_>,
        layout: LayoutContext<'_>,
        style: &CssStyle,
    ) -> f32 {
        let height = style.height.map_or_else(
            || self.auto_container_outer_height(element.children, layout, style),
            |height| style.outer_height(height),
        );
        let sticky_y = self.sticky_y_with_outer_height(style, layout.y, height);
        let sticky_x = self.sticky_x(style, layout.x, layout.width);
        let bottom =
            self.render_sticky_contents(element, layout, style, height, sticky_x, sticky_y);
        layout.y + (bottom - sticky_y)
    }

    fn render_sticky_contents(
        &mut self,
        element: ElementRenderContext<'_>,
        layout: LayoutContext<'_>,
        style: &CssStyle,
        height: f32,
        sticky_x: f32,
        sticky_y: f32,
    ) -> f32 {
        if style.height.is_some() {
            let layout = layout.with_static_flow_offset(layout.x - sticky_x, layout.y - sticky_y);
            return self.render_styled_element(
                element,
                LayoutContext {
                    x: sticky_x,
                    y: sticky_y,
                    style,
                    ..layout
                },
            );
        }
        self.render_auto_height_sticky_contents(element, layout, style, height, sticky_x, sticky_y)
    }

    fn render_auto_height_sticky_contents(
        &mut self,
        element: ElementRenderContext<'_>,
        layout: LayoutContext<'_>,
        style: &CssStyle,
        height: f32,
        sticky_x: f32,
        sticky_y: f32,
    ) -> f32 {
        self.push_premeasured_auto_container_height(
            element.node_id,
            element.children,
            layout,
            style,
            height,
        );
        let layout = layout.with_static_flow_offset(layout.x - sticky_x, layout.y - sticky_y);
        let bottom = self.render_styled_element(
            element,
            LayoutContext {
                x: sticky_x,
                y: sticky_y,
                style,
                ..layout
            },
        );
        self.pop_premeasured_auto_container_height(element.node_id);
        bottom
    }

    pub(super) fn sticky_y(&self, style: &CssStyle, static_y: f32) -> f32 {
        let height = style
            .height
            .map(|height| style.outer_height(height))
            .unwrap_or_else(|| style.minimum_outer_height());
        self.sticky_y_with_outer_height(style, static_y, height)
    }

    fn sticky_y_with_outer_height(&self, style: &CssStyle, static_y: f32, height: f32) -> f32 {
        if style.inset_top.is_none() && style.inset_bottom.is_none() {
            return static_y;
        }
        let mut y = static_y;
        if let Some(top) = style.inset_top {
            y = y.max(self.scroll_y + top);
        }
        if let Some(bottom) = style.inset_bottom {
            y = y.min(self.scroll_y + self.viewport_height - bottom - height);
        }
        if let Some(containing) = self.ownership.containing_blocks.last() {
            let minimum = containing.y;
            let maximum = (containing.y + containing.height - height).max(minimum);
            y = y.clamp(minimum, maximum);
        }
        y
    }

    pub(super) fn sticky_x(&self, style: &CssStyle, static_x: f32, available_width: f32) -> f32 {
        let width = style
            .explicit_width(available_width)
            .or_else(|| style.minimum_outer_width(available_width))
            .unwrap_or(0.0);
        let mut x = static_x;
        if let Some(left) = style.inset_left {
            x = x.max(self.scroll_x + left);
        }
        if let Some(right) = style.inset_right {
            x = x.min(self.scroll_x + self.viewport_width - right - width);
        }
        if let Some(containing) = self.ownership.containing_blocks.last() {
            let minimum = containing.x;
            let maximum = (containing.x + containing.width - width).max(minimum);
            x = x.clamp(minimum, maximum);
        }
        x
    }
}

#[cfg(test)]
#[path = "layout_sticky_tests.rs"]
mod tests;
