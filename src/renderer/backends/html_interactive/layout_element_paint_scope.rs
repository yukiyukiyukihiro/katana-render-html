use super::*;

impl HtmlLayoutRenderer {
    pub(in super::super) fn begin_element_paint_scope(
        &mut self,
        node_id: u64,
        style: &CssStyle,
    ) -> ElementPaintScope {
        let deferred_paint_start = self.begin_stacking_paint_context(node_id, style);
        let auto_clip_paint_order = if deferred_paint_start.is_none() {
            self.reserve_auto_clip_paint_order(style)
        } else {
            None
        };
        ElementPaintScope {
            auto_clip_paint_order,
            deferred_paint_start,
            paint_start: self.svg.len(),
            element_box_start: self.element_boxes.len(),
            records_inline_fragments: self.enter_element_owner(node_id, style),
        }
    }

    pub(in super::super) fn finish_element_paint_scope(
        &mut self,
        scope: ElementPaintScope,
        node_id: u64,
        style: &CssStyle,
    ) {
        self.capture_stacking_context_children();
        let context = self.take_stacking_paint_context(node_id, scope.deferred_paint_start);
        if scope.records_inline_fragments {
            let popped_owner = self.ownership.inline_fragment_owners.pop();
            debug_assert_eq!(popped_owner, Some(node_id));
        }
        let popped_owner = self.ownership.rendering_elements.pop();
        debug_assert_eq!(popped_owner, Some(node_id));
        self.finish_element_paint(scope, node_id, style, context);
    }

    pub(super) fn enter_element_owner(&mut self, node_id: u64, style: &CssStyle) -> bool {
        let records_inline_fragments = style.inline_block && !style.inline_atomic;
        self.ownership.rendering_elements.push(node_id);
        if records_inline_fragments {
            self.ownership.inline_fragment_owners.push(node_id);
        }
        records_inline_fragments
    }

    pub(super) fn finish_element_paint(
        &mut self,
        scope: ElementPaintScope,
        node_id: u64,
        style: &CssStyle,
        context: Option<super::super::layout::StackingPaintContext>,
    ) {
        if let Some(context) = context {
            self.finish_context_paint(
                scope.paint_start,
                scope.element_box_start,
                node_id,
                style,
                context,
            );
            return;
        }
        self.defer_auto_clip_paint(scope.paint_start, node_id, scope.auto_clip_paint_order);
    }
}
