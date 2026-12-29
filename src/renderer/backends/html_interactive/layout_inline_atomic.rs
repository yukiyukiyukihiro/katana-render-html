use super::super::super::html_document::HtmlDocumentNode;
use super::super::constants::{INPUT_HEIGHT, LAYOUT_FLOAT_EPSILON};
use super::super::layout::HtmlLayoutRenderer;
use super::super::style::CssStyle;
use super::super::types::{DetailsContext, LayoutContext};
use super::render::whitespace::advance_pending_inline_space;
use super::state::InlineFlowState;

impl HtmlLayoutRenderer {
    pub(super) fn render_inline_node(
        &mut self,
        node: &HtmlDocumentNode,
        inline_width: f32,
        containing_inline_size: f32,
        inherited: &CssStyle,
        details: DetailsContext,
        inline: &mut InlineFlowState,
    ) {
        let input = input_style(node, inherited);
        if Self::positioned_inline(node, inherited, input.as_ref()) {
            self.render_node(
                node,
                inline.cursor_x,
                inline.y,
                containing_inline_size,
                inherited,
                details,
            );
            return;
        }
        self.render_in_flow_atomic(
            node,
            (inline_width, containing_inline_size),
            inherited,
            details,
            inline,
            input.as_ref(),
        );
    }
    fn positioned_inline(
        node: &HtmlDocumentNode,
        inherited: &CssStyle,
        input: Option<&CssStyle>,
    ) -> bool {
        /* WHY: 静的位置だけを渡し、保留中の空白や通常の行の幅・高さは消費しない。 */
        input.is_some_and(CssStyle::is_out_of_flow)
            || super::InlineMeasurement::is_positioned_image(node, inherited)
    }
    fn render_in_flow_atomic(
        &mut self,
        node: &HtmlDocumentNode,
        (inline_width, containing_inline_size): (f32, f32),
        inherited: &CssStyle,
        details: DetailsContext,
        inline: &mut InlineFlowState,
        input: Option<&CssStyle>,
    ) {
        let is_inline_image = matches!(
            node,
            HtmlDocumentNode::Element { tag, .. } if tag == "img"
        );
        advance_pending_inline_space(inline, inherited);
        prepare_atomic_line(inline, inline_width);
        let element_box_start = self.element_boxes.len();
        let origin_x = inline.cursor_x + inline.mixed_line_offset(0);
        let atomic_y = atomic_line_y(node, inherited, inline, input);
        /* WHY: 画像の描画側は元の包含幅から割合指定を解決する。確定した画像幅を再度掛けない。 */
        let layout_width = if is_inline_image {
            containing_inline_size
        } else {
            inline_width
        };
        inline.bottom = inline
            .bottom
            .max(self.render_node_with_percentage_padding_inline_size(
                node,
                LayoutContext::new(origin_x, atomic_y, layout_width, inherited, details),
                containing_inline_size,
            ));
        self.finish_inline_atomic(
            inline,
            inherited,
            element_box_start,
            is_inline_image.then_some(origin_x + inline_width),
            inline_width,
        );
    }
    fn finish_inline_atomic(
        &mut self,
        inline: &mut InlineFlowState,
        inherited: &CssStyle,
        element_box_start: usize,
        image_right: Option<f32>,
        inline_width: f32,
    ) {
        /* WHY: 画像の下端は基準線なので、画像だけの行でも基準線の下にある領域を確保する。 */
        if image_right.is_some() {
            inline.bottom = inline
                .bottom
                .max(inline.y + inline.line_advance(1, inherited));
        }
        self.record_inline_atomic_fragment(element_box_start, image_right);
        inline.cursor_x += inline_width;
        inline.has_items = true;
    }

    fn record_inline_atomic_fragment(
        &mut self,
        element_box_start: usize,
        image_right: Option<f32>,
    ) {
        let Some(element_box) = self.element_boxes.get(element_box_start) else {
            return;
        };
        if !element_box.participates_in_flow || !element_box.inline_fragments.is_empty() {
            return;
        }
        let (x, y, width, height) = (
            element_box.x,
            element_box.y,
            element_box.width,
            element_box.height,
        );
        self.record_inline_fragment(x, y, width, height);
        /* WHY: 親の範囲は右余白まで含む。画像の切り取りに使う矩形は広げない。 */
        if let Some(right) = image_right
            && right > x + width + LAYOUT_FLOAT_EPSILON
        {
            self.record_inline_fragment(right, y, 0.0, height);
        }
    }
}

fn prepare_atomic_line(inline: &mut InlineFlowState, width: f32) {
    if inline.has_items && inline.cursor_x + width > inline.x + inline.width + LAYOUT_FLOAT_EPSILON
    {
        inline.y = inline.bottom;
        inline.cursor_x = inline.x;
        inline.bottom = inline.y;
        inline.advance_line_index(1);
    }
}

fn atomic_line_y(
    node: &HtmlDocumentNode,
    inherited: &CssStyle,
    inline: &InlineFlowState,
    input: Option<&CssStyle>,
) -> f32 {
    if let Some(metrics) = super::atomic_metrics::inline_box_metrics(node, inherited, inline.width)
    {
        let baseline = inline
            .text_line_style(0, inherited)
            .text_baseline_offset
            .unwrap_or(metrics.baseline);
        return inline.y + (baseline - metrics.baseline).max(0.0);
    }
    input.map_or(inline.y, |style| {
        inline.y + (inherited.line_height - replaced_control_height(style)).max(0.0)
    })
}

fn input_style(node: &HtmlDocumentNode, inherited: &CssStyle) -> Option<CssStyle> {
    let HtmlDocumentNode::Element {
        tag, attributes, ..
    } = node
    else {
        return None;
    };
    if tag != "input" {
        return None;
    }
    Some(CssStyle::from_element(tag, attributes, inherited))
}

fn replaced_control_height(style: &CssStyle) -> f32 {
    style
        .height
        .map(|height| style.outer_height(height))
        .unwrap_or(INPUT_HEIGHT)
        .max(style.minimum_outer_height())
}

#[cfg(test)]
#[path = "layout_inline_atomic_tests.rs"]
mod tests;
