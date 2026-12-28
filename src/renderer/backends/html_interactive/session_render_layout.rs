#[path = "session_render_layout_projection.rs"]
mod projection;
#[path = "session_render_layout_projection_metrics.rs"]
mod projection_metrics;

use super::super::html_document::HtmlDocumentNode;
use super::document::seed_input_values;
use super::layout::HtmlLayoutRenderer;
use super::session::HtmlInteractiveSession;
use super::text_measurement_diagnostic::{
    TextMeasurementDiagnosticScope, finish_layout_svg_trace, finish_layout_total_trace,
};
use super::types::LayoutResult;
use super::{HtmlBrowserError, runtime_failure};
use crate::markdown::svg_rasterize::SvgRasterizeOps;
use projection_metrics::{finish_projection_trace, projection_fingerprint};
use std::collections::HashSet;

impl HtmlInteractiveSession {
    pub(super) fn traced_layout(
        &mut self,
        generation: u64,
    ) -> Result<LayoutResult, HtmlBrowserError> {
        self.published_anchors.clear();
        let total_started = self.trace.start();
        let started = self.trace.start();
        let projection = self.project_nodes()?;
        let nodes = &projection.nodes;
        (self.tab_order, self.pointer_focusable_nodes) =
            super::input_focus::focus_candidates(nodes);
        #[cfg(all(test, target_os = "macos"))]
        font_work::projection(nodes, self, generation);
        self.invalidate_flow_measurements_if_projection_changed(nodes);
        finish_projection_trace(&self.trace, generation, started, nodes);
        let clickable_nodes = self.clickable_nodes(generation)?;
        let rendered = self.render_layout_svg(
            generation,
            nodes,
            &projection.input_author_frame_sources,
            &clickable_nodes,
        )?;
        finish_layout_total_trace(
            &self.trace,
            generation,
            total_started,
            &rendered,
            (self.viewport.width, self.viewport.height),
        );
        Ok(rendered)
    }

    pub(super) fn published_anchor_position(
        &self,
        fragment: &str,
    ) -> Result<Option<f32>, HtmlBrowserError> {
        let Some(position) = self.published_anchors.get(fragment).copied() else {
            return Ok(None);
        };
        /* WHY: 入力値と外部画像は DOM の投影だけでは同じ位置を保証できない。 */
        if self.last_raster.is_none()
            || self.focused_input.is_some()
            || !self.input_values.is_empty()
        {
            return Ok(None);
        }
        /* WHY: クリックで :focus が変わるとリンク先も動く。前のフレームと同じ計算済みスタイルだけを使う。 */
        let current = self.project_nodes()?;
        let unchanged =
            self.flow_projection_fingerprint == Some(projection_fingerprint(&current.nodes));
        Ok(unchanged.then_some(position))
    }

    fn invalidate_flow_measurements_if_projection_changed(&mut self, nodes: &[HtmlDocumentNode]) {
        let fingerprint = projection_fingerprint(nodes);
        if self.flow_projection_fingerprint != Some(fingerprint) {
            self.flow_measurements.borrow_mut().clear();
            self.flow_projection_fingerprint = Some(fingerprint);
        }
    }

    pub(super) fn traced_rasterize(
        &self,
        generation: u64,
        svg: &str,
        generated_clip_provenance: &crate::markdown::svg_rasterize::GeneratedClipProvenance,
        generated_html_text_provenance: &crate::markdown::svg_rasterize::GeneratedHtmlTextProvenance,
        backing: Option<Vec<u8>>,
    ) -> Result<Vec<u8>, HtmlBrowserError> {
        let started = self.trace.start();
        let raster = match backing {
            Some(pixels) => SvgRasterizeOps::rasterize_html_svg_reusing_rgba(
                svg,
                1.0,
                generated_clip_provenance,
                generated_html_text_provenance,
                (self.viewport.width, self.viewport.height),
                pixels,
            ),
            None => SvgRasterizeOps::rasterize_html_svg_with_text_provenance(
                svg,
                1.0,
                generated_clip_provenance,
                generated_html_text_provenance,
            ),
        }
        .map_err(|error| runtime_failure(error.to_string()))?;
        self.validate_raster_dimensions(raster.width, raster.height)?;
        self.trace.finish(
            generation,
            "svg_rasterize",
            started,
            &[("rgba_bytes", raster.rgba.len())],
        );
        Ok(raster.rgba)
    }

    #[cfg(test)]
    pub(super) fn rasterize(&self, svg: &str) -> Result<Vec<u8>, HtmlBrowserError> {
        self.traced_rasterize(
            self.generation + 1,
            svg,
            &crate::markdown::svg_rasterize::GeneratedClipProvenance::default(),
            &crate::markdown::svg_rasterize::GeneratedHtmlTextProvenance::default(),
            None,
        )
    }
}

#[cfg(all(test, target_os = "macos"))]
#[path = "session_render_font_work_observer.rs"]
pub(super) mod font_work;

#[cfg(test)]
#[path = "session_render_layout_contract_tests.rs"]
mod contract_tests;

#[path = "session_render_layout_svg_content.rs"]
mod svg_content;
