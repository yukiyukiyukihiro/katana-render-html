use super::super::HtmlInteractiveSession;
use super::support::{TestResult, to_string};
use crate::renderer::backends::html_browser::{
    HtmlBrowserFrame, HtmlBrowserInput, HtmlBrowserSource, HtmlBrowserViewport,
};
use crate::renderer::backends::html_css::HtmlAttributes;
use crate::renderer::backends::html_css_selector::{CssAncestor, CssSelector};
use crate::renderer::backends::html_document::HtmlDocumentNode;
use crate::renderer::backends::html_interactive::types::LayoutResult;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

#[test]
fn writes_fixture_toc_diagnostic_when_requested() -> TestResult {
    let Some(output) = std::env::var_os("KRR_HTML_TOC_DIAGNOSTIC_OUTPUT") else {
        return Ok(());
    };
    let output = PathBuf::from(output);
    fs::create_dir_all(&output).map_err(to_string)?;
    let (source, width, height, scale) = diagnostic_source()?;
    let report = probe_viewport(&source, &output, width, height, scale)?;
    write_report(&output, &source, report)
}

fn diagnostic_source() -> TestResult<(HtmlBrowserSource, u32, u32, f32)> {
    let input = std::env::var_os("KRR_HTML_TOC_DIAGNOSTIC_INPUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/html/anonymized-requirements.html")
        });
    let input = input.canonicalize().map_err(to_string)?;
    let html = fs::read_to_string(&input).map_err(to_string)?;
    let origin =
        url::Url::from_file_path(&input).map_err(|()| "invalid fixture origin".to_string())?;
    let source = HtmlBrowserSource::new(html, origin.as_str()).map_err(to_string)?;
    let width = diagnostic_dimension("KRR_HTML_TOC_DIAGNOSTIC_WIDTH", 1280)?;
    let height = diagnostic_dimension("KRR_HTML_TOC_DIAGNOSTIC_HEIGHT", 900)?;
    let scale = std::env::var("KRR_HTML_TOC_DIAGNOSTIC_SCALE")
        .unwrap_or_else(|_| "1".to_owned())
        .parse::<f32>()
        .map_err(to_string)?;
    Ok((source, width, height, scale))
}

struct PreparedCapture {
    frame: HtmlBrowserFrame,
    layout: LayoutResult,
    target: (f32, f32, f32, f32),
}

struct CaptureContext<'a> {
    output: &'a Path,
    viewport: HtmlBrowserViewport,
    width: u32,
    height: u32,
    index: usize,
    entry: &'a TocEntry,
}

struct FrameState {
    scroll_y: f32,
    content_height: f32,
    generation: u64,
    viewport: HtmlBrowserViewport,
    fragment: String,
    target: (f32, f32, f32, f32),
}

pub(super) fn capture_catalog_all_toc_links(
    session: &mut HtmlInteractiveSession,
    output: &Path,
    width: u32,
    height: u32,
    scale: f32,
) -> TestResult<Vec<Value>> {
    fs::create_dir_all(output).map_err(to_string)?;
    let entries = toc_entries(session, width as f32)?;
    validate_catalog_toc_request(session, &entries, width, height, scale)?;
    let source = session.source.clone();
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            capture_catalog_toc_link(session, output, width, height, index, entry, &source)
        })
        .collect()
}

struct CatalogTocClick {
    hash_before: String,
    pointer_trace: Vec<Value>,
    prepared: PreparedCapture,
}

fn diagnostic_dimension(name: &str, default: u32) -> TestResult<u32> {
    match std::env::var(name) {
        Ok(value) => value.parse().map_err(to_string),
        Err(std::env::VarError::NotPresent) => Ok(default),
        Err(error) => Err(to_string(error)),
    }
}

struct TocEntry {
    node_id: u64,
    target_node_id: u64,
    hash: String,
}

#[path = "toc_diagnostic_viewport_entries.rs"]
mod viewport_entries;
use viewport_entries::{probe_viewport, toc_entries};

#[path = "toc_diagnostic_state_capture.rs"]
mod state_capture;
use state_capture::{assert_fragment, capture_entry, prepare_capture};

#[path = "toc_diagnostic_catalog_click.rs"]
mod catalog_click;
use catalog_click::{capture_catalog_toc_link, click_entry, validate_catalog_toc_request};

#[path = "toc_diagnostic_write_capture.rs"]
mod write_capture;
use write_capture::{capture_entries, write_capture, write_report};
