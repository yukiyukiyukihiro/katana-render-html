use super::super::script::{
    check_bridge_error, dom_state_unavailable_error, evaluate, evaluate_value,
    perform_microtask_checkpoint,
};
use super::StaticHtmlRuntimeSession;
use super::session_interaction::discarded_runtime_error;
use crate::private_v8 as v8;
#[cfg(test)]
use crate::renderer::backends::html_runtime::dom_state::LayoutMetric;
use crate::renderer::backends::html_runtime::dom_state::{
    HtmlDomBridgeState, LayoutMetricWithIntersection,
};
use crate::renderer::backends::html_runtime::types::HtmlRuntimeError;

impl StaticHtmlRuntimeSession {
    #[cfg(test)]
    pub(in crate::renderer::backends) fn update_layout_metrics(
        &mut self,
        viewport_width: f32,
        viewport_height: f32,
        scroll_y: f32,
        boxes: impl IntoIterator<Item = LayoutMetric>,
    ) -> Result<bool, HtmlRuntimeError> {
        self.update_layout_metrics_xy_with_intersection_metadata(
            viewport_width,
            viewport_height,
            (0.0, scroll_y),
            boxes.into_iter().map(|geometry| (geometry, None)),
        )
    }

    pub(in crate::renderer::backends) fn update_layout_metrics_xy_with_intersection_metadata(
        &mut self,
        viewport_width: f32,
        viewport_height: f32,
        scroll_offset: (f32, f32),
        boxes: impl IntoIterator<Item = LayoutMetricWithIntersection>,
    ) -> Result<bool, HtmlRuntimeError> {
        if let Some(state) = &mut self.scriptless {
            #[cfg(test)]
            state
                .observer
                .record_geometry(viewport_width, viewport_height, scroll_offset, boxes);
            #[cfg(not(test))]
            let _ = state;
            return Ok(false);
        }
        self.update_layout_metrics_from_boxes(viewport_width, viewport_height, scroll_offset, boxes)
    }

    fn update_layout_metrics_from_boxes(
        &mut self,
        viewport_width: f32,
        viewport_height: f32,
        scroll_offset: (f32, f32),
        boxes: impl IntoIterator<Item = LayoutMetricWithIntersection>,
    ) -> Result<bool, HtmlRuntimeError> {
        self.set_layout_metrics(viewport_width, viewport_height, scroll_offset, boxes)?;
        let observer_work = self.has_intersection_observer_work();
        if !self.discard_on_timeout(observer_work)? {
            return Ok(false);
        }
        let before = self.snapshot()?;
        let refresh_result = self.refresh_intersection_observers();
        self.discard_on_timeout(refresh_result)?;
        self.snapshot_changed(&before)
    }

    fn has_intersection_observer_work(&mut self) -> Result<bool, HtmlRuntimeError> {
        let isolate = self.isolate.as_mut().ok_or_else(discarded_runtime_error)?;
        let context = self.context.as_ref().ok_or_else(discarded_runtime_error)?;
        v8::scope!(let handle_scope, isolate);
        let context = v8::Local::new(handle_scope, context);
        let context_scope = &mut v8::ContextScope::new(handle_scope, context);
        v8::tc_scope!(let scope, &mut **context_scope);
        let has_work = evaluate_value(
            scope,
            "krr-html-intersection-observer-work",
            "globalThis.__krrPrepareIntersectionObservers() || globalThis.__krrPrepareResizeObservers?.();",
        )?
        .is_true();
        check_bridge_error(scope)?;
        Ok(has_work)
    }

    fn set_layout_metrics(
        &mut self,
        viewport_width: f32,
        viewport_height: f32,
        scroll_offset: (f32, f32),
        boxes: impl IntoIterator<Item = LayoutMetricWithIntersection>,
    ) -> Result<(), HtmlRuntimeError> {
        let isolate = self.isolate.as_mut().ok_or_else(discarded_runtime_error)?;
        let state = isolate
            .get_slot::<HtmlDomBridgeState>()
            .ok_or_else(dom_state_unavailable_error)?;
        state.set_layout_metrics_xy(viewport_width, viewport_height, scroll_offset, boxes);
        Ok(())
    }

    fn refresh_intersection_observers(&mut self) -> Result<(), HtmlRuntimeError> {
        let isolate = self.isolate.as_mut().ok_or_else(discarded_runtime_error)?;
        let context = self.context.as_ref().ok_or_else(discarded_runtime_error)?;
        v8::scope!(let handle_scope, isolate);
        let context = v8::Local::new(handle_scope, context);
        let context_scope = &mut v8::ContextScope::new(handle_scope, context);
        v8::tc_scope!(let scope, &mut **context_scope);
        evaluate(
            scope,
            "krr-html-intersection-layout-sync",
            "globalThis.__krrRefreshResizeObservers?.();globalThis.__krrRefreshIntersectionObservers();",
        )
        .and_then(|()| perform_microtask_checkpoint(scope))
        .and_then(|()| check_bridge_error(scope))
    }

    fn snapshot_changed(&self, before: &str) -> Result<bool, HtmlRuntimeError> {
        Ok(before != self.snapshot()?)
    }
}

#[cfg(test)]
#[path = "session_layout_metrics_tests.rs"]
mod tests;
