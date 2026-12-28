use image::ImageEncoder;
use katana_render_support::test_support::probe_io::ProbeIo;
use katana_svg_engine::markdown::svg_rasterize::GlyphPaintDiagnostic;
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    input: PathBuf,
    output: PathBuf,
    width: u32,
    height: u32,
    expected_source_sha256: String,
}

struct SvgCapture {
    render_input_sha: String,
    render_input_paint_call: u64,
    resolved_svg_sha: String,
}

struct CaptureAssets {
    svg: SvgCapture,
    actual_binary_sha: String,
}

#[test]
#[ignore = "diagnostic only; requires a fresh request and output directory"]
fn ignored_html_frame_and_font_audit_are_saved_together() -> Result<(), String> {
    capture_frame(true)
}

#[test]
#[ignore = "diagnostic only; requires a fresh request and output directory"]
fn ignored_html_frame_is_saved_without_glyph_requirement() -> Result<(), String> {
    capture_frame(false)
}

fn capture_frame(require_glyphs: bool) -> Result<(), String> {
    let (request, html, source_sha, origin) = read_request()?;
    let glyph_paint_capture = GlyphPaintDiagnostic::capture_all();
    let (session, audit) =
        super::open_html_with_audit(&html, &origin, request.width, request.height)?;
    let frame = session
        .latest_frame()
        .ok_or("HTML session produced no frame")?;
    if require_glyphs {
        super::assert_valid_paint_evidence(&audit)?;
    } else {
        assert_frame_paint_evidence(&audit)?;
    }
    if (frame.viewport.width, frame.viewport.height) != (request.width, request.height)
        || frame.viewport.device_scale_factor != 1.0
    {
        return Err("actual frame viewport differs from request".to_owned());
    }
    let glyph_paint_capture = glyph_paint_capture.report();
    save_capture(
        &request,
        &source_sha,
        &origin,
        frame,
        audit,
        glyph_paint_capture,
    )
}

pub(super) fn assert_frame_paint_evidence(
    audit: &serde_json::Value,
) -> Result<&[serde_json::Value], String> {
    let calls = audit["finalGlyphPaintCalls"]
        .as_u64()
        .filter(|calls| *calls > 0)
        .ok_or("HTML session produced no observed SVG paint calls")?;
    let trees = audit["finalGlyphTrees"]
        .as_array()
        .filter(|trees| !trees.is_empty())
        .ok_or("HTML session produced no final glyph tree records")?;
    if !trees.iter().all(|tree| {
        tree["paintCall"]
            .as_u64()
            .is_some_and(|call| (1..=calls).contains(&call))
    }) {
        return Err("glyph tree paint call is outside the observed range".to_owned());
    }
    Ok(trees)
}

fn save_capture(
    request: &Request,
    source_sha: &str,
    origin: &str,
    frame: &crate::HtmlBrowserFrame,
    audit: serde_json::Value,
    glyph_paint_capture: serde_json::Value,
) -> Result<(), String> {
    let actual_binary_sha = actual_binary_sha()?;
    save_frame_png(request, frame)?;
    let assets = CaptureAssets {
        svg: save_svg_capture(request, &audit)?,
        actual_binary_sha,
    };
    let report = capture_report(
        request,
        source_sha,
        origin,
        frame,
        &assets,
        &audit,
        glyph_paint_capture,
    );
    write_report(request, &report)
}

fn actual_binary_sha() -> Result<String, String> {
    let binary = std::fs::read(std::env::current_exe().map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())?;
    Ok(ProbeIo::sha256(&binary))
}

fn save_frame_png(request: &Request, frame: &crate::HtmlBrowserFrame) -> Result<(), String> {
    let png = encode_png(&frame.pixels, frame.viewport.width, frame.viewport.height)?;
    write_fresh(&request.output.join("frame.png"), &png)
}

fn capture_report(
    request: &Request,
    source_sha: &str,
    origin: &str,
    frame: &crate::HtmlBrowserFrame,
    assets: &CaptureAssets,
    audit: &serde_json::Value,
    glyph_paint_capture: serde_json::Value,
) -> serde_json::Value {
    serde_json::json!({
        "sourceSha256": source_sha,
        "renderInputSvgSha256": assets.svg.render_input_sha,
        "renderInputPaintCall": assets.svg.render_input_paint_call,
        "resolvedSvgPath": request.output.join("resolved-svg.svg"),
        "resolvedSvgSha256": assets.svg.resolved_svg_sha,
        "origin": origin,
        "viewport": {"width": frame.viewport.width, "height": frame.viewport.height, "scale": frame.viewport.device_scale_factor, "scrollY": frame.scroll_y},
        "actualBinarySha256": assets.actual_binary_sha,
        "rgbaSha256": ProbeIo::sha256(&frame.pixels),
        "glyphPaintCapture": glyph_paint_capture,
        "formalAcceptance": false,
        "audit": audit,
    })
}

fn write_report(request: &Request, report: &serde_json::Value) -> Result<(), String> {
    write_fresh(
        &request.output.join("report.json"),
        &serde_json::to_vec_pretty(report).map_err(|error| error.to_string())?,
    )
}

fn encode_png(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let expected =
        width as usize * height as usize * image::ExtendedColorType::Rgba8.channel_count() as usize;
    if rgba.len() != expected {
        return Err("RGBA frame dimensions do not match request".to_owned());
    }
    let mut png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(rgba, width, height, image::ExtendedColorType::Rgba8)
        .map_err(|error| error.to_string())?;
    Ok(png)
}

fn write_fresh(path: &Path, bytes: &[u8]) -> Result<(), String> {
    ProbeIo::write_fresh_file(path, bytes).map_err(|error| error.to_string())
}

#[path = "svg_rasterize_html_font_frame_diagnostic_svg_capture_tests.rs"]
mod svg_capture;
use svg_capture::save_svg_capture;

#[path = "svg_rasterize_html_font_frame_diagnostic_request_tests.rs"]
mod request;
use request::read_request;
