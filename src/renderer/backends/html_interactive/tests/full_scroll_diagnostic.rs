use super::super::HtmlInteractiveSession;
use super::support::{TestResult, to_string};
use crate::renderer::backends::html_browser::{
    HtmlBrowserFrame, HtmlBrowserInput, HtmlBrowserSource, HtmlBrowserViewport,
};
use crate::renderer::backends::html_interactive::types::LayoutResult;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

const HTML_SHA256: &str = "75a2a855c10c368b6aa6b5ba8f82259d882e9797cda345acc394ee3405474f61";
const SCROLL_COVERAGE_STEP_RATIO: f32 = 0.8;
const SCROLL_COVERAGE_EPSILON: f32 = 0.01;

struct Scroll {
    requested: f32,
    actual: f32,
}
struct Spec {
    path: PathBuf,
    sha: String,
    html_path: String,
    width: u32,
    height: u32,
    scale: f32,
    max_scroll_y: f32,
    scrolls: Vec<Scroll>,
}
struct Context {
    source_path: PathBuf,
    source: HtmlBrowserSource,
    html_sha: String,
    binary_sha: String,
    nonce: String,
}

#[derive(Clone, Copy)]
struct Snapshot {
    generation: u64,
    scroll_y: f32,
    content_height: f32,
    viewport: HtmlBrowserViewport,
}

struct PreparedCapture {
    frame: HtmlBrowserFrame,
    layout: LayoutResult,
    snapshot: Snapshot,
    source_before: String,
    binary_before: String,
}

struct CaptureRequest<'a> {
    context: &'a Context,
    dir: &'a Path,
    spec: &'a Spec,
    index: usize,
    scroll: &'a Scroll,
}

struct CaptureArtifacts {
    png: PathBuf,
    svg: PathBuf,
}

#[test]
fn writes_full_scroll_layout_diagnostic_when_requested() -> TestResult {
    let Some(raw_output) = std::env::var_os("KRR_HTML_FULL_SCROLL_DIAGNOSTIC_OUTPUT") else {
        return Ok(());
    };
    let output = PathBuf::from(raw_output);
    let nonce = std::env::var("KRR_HTML_FULL_SCROLL_DIAGNOSTIC_NONCE").map_err(to_string)?;
    validate_nonce(&nonce)?;
    if output.exists() {
        return Err("diagnostic output must be new".into());
    }
    fs::create_dir_all(&output).map_err(to_string)?;
    let context = diagnostic_context(nonce)?;
    let reports = manifest_paths()?
        .into_iter()
        .map(|path| capture_manifest(&context, &output, &path))
        .collect::<TestResult<Vec<_>>>()?;
    let report = json!({"htmlSha256": context.html_sha, "executionNonce": context.nonce, "binarySha256": context.binary_sha, "independentChromeAcceptance": false, "performanceAcceptance": false, "viewports": reports});
    write_json(&output.join("full-scroll-report.json"), &report)
}

fn validate_nonce(value: &str) -> TestResult {
    if value.is_empty()
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err("invalid execution nonce".into());
    }
    Ok(())
}

fn manifest_paths() -> TestResult<Vec<PathBuf>> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tmp/html-scroll-coverage");
    let names = std::env::var("KRR_HTML_FULL_SCROLL_DIAGNOSTIC_MANIFESTS")
        .ok()
        .map(|s| s.split(':').map(PathBuf::from).collect())
        .unwrap_or_else(|| {
            vec![
                base.join("full-png-current-1280/scroll-coverage.json"),
                base.join("full-png-current-960/scroll-coverage.json"),
                base.join("full-png-current-620/scroll-coverage.json"),
            ]
        });
    names
        .into_iter()
        .map(|p| p.canonicalize().map_err(to_string))
        .collect()
}

const COVERAGE_TEST_VIEWPORT_HEIGHT: f32 = 100.0;
const COVERAGE_TEST_MAX_SCROLL_Y: f32 = 200.0;
const COVERAGE_TEST_STEP: f32 = 80.0;
const COVERAGE_TEST_GAP_START: f32 = 60.0;
const COVERAGE_TEST_NEAR_BOTTOM: f32 = 180.0;
const COVERAGE_TEST_INTERIOR_END: f32 = 160.0;
const COVERAGE_TEST_PAST_BOTTOM_REQUEST: f32 = f32::MAX;
const COVERAGE_TEST_NONZERO_TOP: f32 = 1.0;

#[test]
fn full_scroll_diagnostic_rejects_invalid_nonce() {
    assert!(validate_nonce("").is_err());
    assert!(validate_nonce("bad/path").is_err());
    assert!(validate_nonce("run-20261007").is_ok());
}

#[path = "full_scroll_diagnostic_capture_fixture.rs"]
mod capture_fixture;
use capture_fixture::{capture_manifest, diagnostic_context, sha256, sha256_file};

#[path = "full_scroll_diagnostic_manifest_scrolls.rs"]
mod manifest_scrolls;
use manifest_scrolls::{read_spec, validate_unique_scrolls};

#[path = "full_scroll_diagnostic_capture_stale.rs"]
mod capture_stale;
use capture_stale::prepare_capture;

#[path = "full_scroll_diagnostic_coverage_accepts.rs"]
mod coverage_accepts;
use coverage_accepts::validate_scroll_coverage;

#[path = "full_scroll_diagnostic_write_capture.rs"]
mod write_capture;
use write_capture::{write_json, write_partial, write_prepared_capture};
