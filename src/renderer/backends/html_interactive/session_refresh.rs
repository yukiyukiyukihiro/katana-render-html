use super::super::raster_identity::RasterIdentity;
use super::super::types::LayoutResult;
use super::{HtmlBrowserError, HtmlBrowserFrame, HtmlInteractiveSession, runtime_failure};
use crate::renderer::backends::html_browser::HtmlBrowserScrollMetrics;

struct FrameUpdate {
    render: LayoutResult,
    metrics: HtmlBrowserScrollMetrics,
    pixels: Vec<u8>,
    retained: bool,
    identity: Option<RasterIdentity>,
}
impl HtmlInteractiveSession {
    pub(in crate::renderer::backends) fn refresh_preserving_frame(
        &mut self,
        frame: &mut HtmlBrowserFrame,
    ) -> Result<bool, HtmlBrowserError> {
        if !self.frame_matches_refresh_contract(frame) {
            self.refresh_frame()?;
            return Ok(false);
        }
        self.viewport.validate()?;
        #[cfg(all(test, target_os = "macos"))]
        let _font_observer =
            crate::markdown::svg_rasterize::SvgRasterizeOps::font_work_frame_scope();
        let generation = self.generation + 1;
        let total_started = self.trace.start();
        let FrameUpdate {
            render,
            metrics,
            pixels,
            retained,
            identity,
        } = self.render_preserving_frame(frame, generation)?;
        let started = self.trace.start();
        if retained {
            self.store_frame(render, pixels)?;
        } else {
            self.publish_refreshed_frame(frame, render, metrics, pixels, identity, generation);
        }
        self.trace.finish(generation, "frame_store", started, &[]);
        self.trace
            .finish(generation, "frame_total", total_started, &[]);
        Ok(!retained)
    }

    fn frame_matches_refresh_contract(&self, frame: &HtmlBrowserFrame) -> bool {
        frame.viewport == self.viewport
            && frame.origin == self.source.origin
            && frame.generation == self.generation
            && self.latest_frame.is_none()
    }

    fn publish_refreshed_frame(
        &mut self,
        frame: &mut HtmlBrowserFrame,
        render: LayoutResult,
        metrics: HtmlBrowserScrollMetrics,
        pixels: Vec<u8>,
        identity: Option<RasterIdentity>,
        generation: u64,
    ) {
        frame.pixels = pixels;
        self.last_raster = identity;
        frame.generation = generation;
        frame.scroll_y = metrics.scroll_y;
        frame.content_height = metrics.content_height;
        self.generation = generation;
        self.latest_scroll_metrics = Some(metrics);
        #[cfg(all(test, target_os = "macos"))]
        super::super::session_render_layout::font_work::frame(Some(frame), &self.source);
        self.store_layout_geometry(render);
    }

    fn render_preserving_frame(
        &mut self,
        frame: &mut HtmlBrowserFrame,
        generation: u64,
    ) -> Result<FrameUpdate, HtmlBrowserError> {
        self.font_cache.clone().with_frame(|| {
            let render = self.layout_frame(generation, false)?;
            let metrics = self.frame_metrics(generation, &render)?;
            let identity = RasterIdentity::capture(&render, frame.pixels.len());
            if identity.is_some() && identity == self.last_raster {
                /* WHY: 画素が同じ場合もヒット領域とスクロール情報は新しい世代に更新する。 */
                return Ok(FrameUpdate {
                    render,
                    metrics,
                    pixels: std::mem::take(&mut frame.pixels),
                    retained: false,
                    identity,
                });
            }
            let (pixels, retained) =
                self.rasterize_preserving_backing(&render, frame, generation)?;
            Ok(FrameUpdate {
                render,
                metrics,
                pixels,
                retained,
                identity,
            })
        })
    }

    fn rasterize_preserving_backing(
        &mut self,
        render: &LayoutResult,
        frame: &mut HtmlBrowserFrame,
        generation: u64,
    ) -> Result<(Vec<u8>, bool), HtmlBrowserError> {
        let started = self.trace.start();
        let (raster, retained) =
            crate::markdown::svg_rasterize::SvgRasterizeOps::rasterize_html_svg_preserving_backing(
                &render.svg,
                1.0,
                &render.generated_clip_provenance,
                render.generated_html_text_provenance.provenance(),
                (self.viewport.width, self.viewport.height),
                std::mem::take(&mut frame.pixels),
            );
        let retained = if let Some(retained) = retained {
            frame.pixels = retained;
            true
        } else {
            false
        };
        let raster = raster.map_err(|error| runtime_failure(error.to_string()))?;
        if retained {
            self.validate_raster_dimensions(raster.width, raster.height)?;
        }
        self.trace.finish(
            generation,
            "svg_rasterize",
            started,
            &[("rgba_bytes", raster.rgba.len())],
        );
        Ok((raster.rgba, retained))
    }
}
