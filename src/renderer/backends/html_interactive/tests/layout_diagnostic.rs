use super::super::HtmlInteractiveSession;
use super::support::{TestResult, to_string};
use crate::renderer::backends::html_browser::{
    HtmlBrowserInput, HtmlBrowserSource, HtmlBrowserViewport,
};
use crate::renderer::backends::html_document::HtmlDocumentNode;
use serde_json::json;
use std::{collections::HashSet, fs};

#[test]
fn writes_fixture_layout_diagnostic_when_requested() -> TestResult {
    let Some(output) = std::env::var_os("KRR_HTML_LAYOUT_DIAGNOSTIC_OUTPUT") else {
        return Ok(());
    };
    create_diagnostic_directory(&output)?;
    let source = diagnostic_source()?;
    let viewport = HtmlBrowserViewport::new(
        diagnostic_dimension("KRR_HTML_LAYOUT_DIAGNOSTIC_WIDTH", 1280)?,
        diagnostic_dimension("KRR_HTML_LAYOUT_DIAGNOSTIC_HEIGHT", 900)?,
        1.0,
    )
    .map_err(to_string)?;
    let capture = diagnostic_capture_from_selection(diagnostic_selection()?);
    let mut session = HtmlInteractiveSession::start(source, viewport).map_err(to_string)?;
    apply_diagnostic_scroll(&mut session)?;
    let layout = session.layout().map_err(to_string)?;
    fs::write(
        std::path::Path::new(&output).with_extension("svg"),
        layout.svg,
    )
    .map_err(to_string)?;
    let snapshot = session.runtime.snapshot().map_err(to_string)?;
    let report = diagnostic_report_with_capture(&session, snapshot, viewport, &capture);
    write_diagnostic_files(&output, &report, session.latest_frame())
}

struct DiagnosticSelection {
    text: Option<String>,
    id: Option<String>,
    family: Option<String>,
}

#[cfg(not(target_os = "macos"))]
struct DiagnosticCapture;

#[cfg(target_os = "macos")]
fn diagnostic_report_with_capture(
    session: &HtmlInteractiveSession,
    snapshot: String,
    viewport: HtmlBrowserViewport,
    capture: &Option<crate::markdown::svg_rasterize::GlyphPaintDiagnostic>,
) -> serde_json::Value {
    diagnostic_report(
        session,
        snapshot,
        viewport,
        diagnostic_glyph_paint(capture),
        diagnostic_glyph_route(capture),
    )
}

#[cfg(not(target_os = "macos"))]
fn diagnostic_report_with_capture(
    session: &HtmlInteractiveSession,
    snapshot: String,
    viewport: HtmlBrowserViewport,
    _: &DiagnosticCapture,
) -> serde_json::Value {
    diagnostic_report(session, snapshot, viewport, None, None)
}

#[cfg(target_os = "macos")]
fn diagnostic_capture(
    selected_text: Option<&str>,
    selected_svg_text_id: Option<&str>,
    selected_svg_font_family: Option<&str>,
) -> Option<crate::markdown::svg_rasterize::GlyphPaintDiagnostic> {
    selected_text.map(|text| match selected_svg_text_id {
        Some(id) => match selected_svg_font_family {
            Some(family) => {
                crate::markdown::svg_rasterize::GlyphPaintDiagnostic::for_svg_font(text, id, family)
            }
            None => crate::markdown::svg_rasterize::GlyphPaintDiagnostic::for_svg_text(text, id),
        },
        None => crate::markdown::svg_rasterize::GlyphPaintDiagnostic::for_text(text),
    })
}

#[cfg(target_os = "macos")]
fn diagnostic_capture_from_selection(
    selection: DiagnosticSelection,
) -> Option<crate::markdown::svg_rasterize::GlyphPaintDiagnostic> {
    diagnostic_capture(
        selection.text.as_deref(),
        selection.id.as_deref(),
        selection.family.as_deref(),
    )
}

#[cfg(not(target_os = "macos"))]
fn diagnostic_capture_from_selection(selection: DiagnosticSelection) -> DiagnosticCapture {
    let _ = (selection.text, selection.id, selection.family);
    DiagnosticCapture
}

#[cfg(target_os = "macos")]
fn diagnostic_glyph_paint(
    capture: &Option<crate::markdown::svg_rasterize::GlyphPaintDiagnostic>,
) -> Option<serde_json::Value> {
    capture.as_ref().map(|scope| scope.projection())
}

#[cfg(target_os = "macos")]
fn diagnostic_glyph_route(
    capture: &Option<crate::markdown::svg_rasterize::GlyphPaintDiagnostic>,
) -> Option<serde_json::Value> {
    capture.as_ref().map(|scope| scope.route_projection())
}

#[path = "layout_diagnostic_selected_text.rs"]
mod selected_text;
use selected_text::{
    apply_diagnostic_scroll, create_diagnostic_directory, diagnostic_dimension,
    diagnostic_selection, diagnostic_source, write_diagnostic_files,
};

#[path = "layout_diagnostic_projected_elements.rs"]
mod projected_elements;
use projected_elements::diagnostic_report;
