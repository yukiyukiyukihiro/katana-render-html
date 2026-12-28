use super::*;

impl HtmlInteractiveSession {
    pub(super) fn render_layout_svg(
        &mut self,
        generation: u64,
        nodes: &[HtmlDocumentNode],
        input_author_frame_sources: &std::collections::HashMap<u64, String>,
        clickable_nodes: &HashSet<u64>,
    ) -> Result<LayoutResult, HtmlBrowserError> {
        self.refresh_input_values(nodes)?;
        let started = self.trace.start();
        let flow_before = self.flow_stats();
        let mut text_diagnostic = TextMeasurementDiagnosticScope::enter(self.trace.enabled());
        let mut svg_diagnostic =
            SvgRasterizeOps::begin_html_measurement_diagnostic(self.trace.enabled());
        let rendered =
            self.render_svg_content(nodes, input_author_frame_sources, clickable_nodes)?;
        let flow_after = self.flow_stats();
        let text_stats = text_diagnostic.finish();
        let svg_stats = svg_diagnostic.finish();
        finish_layout_svg_trace(
            &self.trace,
            generation,
            started,
            &rendered,
            flow_before,
            flow_after,
            (text_stats, svg_stats),
        );
        Ok(rendered)
    }

    pub(super) fn refresh_input_values(
        &mut self,
        nodes: &[HtmlDocumentNode],
    ) -> Result<(), HtmlBrowserError> {
        let values = &mut self.state.input_values;
        values.clear();
        seed_input_values(nodes, values, &|id| self.runtime.textarea_value(id))
            .map_err(runtime_failure)
    }

    pub(super) fn flow_stats(&self) -> (usize, usize) {
        if self.trace.enabled() {
            self.flow_measurements.borrow().stats()
        } else {
            (0, 0)
        }
    }

    pub(super) fn render_svg_content(
        &self,
        nodes: &[HtmlDocumentNode],
        input_author_frame_sources: &std::collections::HashMap<u64, String>,
        clickable_nodes: &HashSet<u64>,
    ) -> Result<LayoutResult, HtmlBrowserError> {
        #[cfg(windows)]
        let mut retry = false;
        SvgRasterizeOps::with_html_font_render_scope(|| {
            #[cfg(windows)]
            {
                if std::mem::replace(&mut retry, true) {
                    /* WHY: フォントが変わった再試行では、前のフォントで測定した高さを使わない。 */
                    self.flow_measurements.borrow_mut().clear();
                }
                SvgRasterizeOps::enable_windows_font_snapshots();
            }
            HtmlLayoutRenderer::render_with_clickable_nodes_and_cache_and_input_frame_sources(
                nodes,
                self.viewport,
                (self.scroll_geometry.scroll_x, self.scroll_geometry.scroll_y),
                (&self.input_values, self.focused_input),
                clickable_nodes,
                input_author_frame_sources,
                std::rc::Rc::clone(&self.flow_measurements),
            )
        })
        .map_err(runtime_failure)
    }

    pub(super) fn clickable_nodes(
        &self,
        generation: u64,
    ) -> Result<HashSet<u64>, HtmlBrowserError> {
        let started = self.trace.start();
        let nodes = self
            .runtime
            .event_target_ids("click")
            .map_err(runtime_failure)?;
        self.trace.finish(
            generation,
            "event_targets",
            started,
            &[("clickable_nodes", nodes.len())],
        );
        Ok(nodes)
    }
}
