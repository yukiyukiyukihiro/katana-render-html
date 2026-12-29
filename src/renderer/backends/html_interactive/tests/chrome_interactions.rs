use super::super::HtmlInteractiveSession;
use super::support::{TestResult, click_element, to_string};
use crate::renderer::backends::html_browser::{
    HtmlBrowserInput, HtmlBrowserSource, HtmlBrowserViewport, HtmlRuntime,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs;
use std::time::Instant;

const MILLIS_PER_SECOND: f64 = 1000.0;
const INTERACTION_CONTRACT_MAX_MS: u32 = 3000;

const INTERACTION_FIXTURE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/html/interaction-fidelity.html"
));

#[derive(Clone, Debug, PartialEq, Eq)]
struct SemanticState {
    expanded: Option<String>,
    input_value: Option<String>,
    result: String,
}

#[test]
fn interaction_state_is_derived_from_the_runtime_snapshot() -> TestResult {
    let action_state = action_state()?;
    assert_eq!(action_state.expanded.as_deref(), Some("true"));
    assert_eq!(action_state.result, "opened");

    let form_state = form_state()?;
    assert_eq!(form_state.input_value.as_deref(), Some("ok"));
    assert_eq!(form_state.result, "submitted");

    let link_url = link_url()?;
    assert!(link_url.contains("interaction-fidelity.html?linked=1"));

    let (scroll_y, content_height) = scroll_metrics()?;
    assert!(scroll_y > 0.0);
    write_report_if_requested(
        &link_url,
        &action_state,
        &form_state,
        scroll_y,
        content_height,
    )?;
    Ok(())
}

fn scroll_metrics() -> TestResult<(f32, f32)> {
    let mut session = session()?;
    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: 0.0,
            delta_y: 600.0,
        })
        .map_err(to_string)?;
    let frame = session
        .latest_frame()
        .ok_or_else(|| "scroll frame is missing".to_string())?;
    Ok((frame.scroll_y, frame.content_height))
}

fn text_content(snapshot: &str, attribute: &str) -> Option<String> {
    let marker = format!("{attribute}=\"");
    let start = snapshot.find(&marker)?;
    let tag_end = snapshot[start..].find('>')? + start + 1;
    let end = snapshot[tag_end..].find('<')? + tag_end;
    Some(snapshot[tag_end..end].to_string())
}

fn interaction_fixture_sha256() -> TestResult<String> {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/html/interaction-fidelity.html"
    );
    let bytes = fs::read(fixture).map_err(to_string)?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    Ok(digest_hex(hasher.finalize().as_slice()))
}

fn digest_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[path = "chrome_interactions_interaction_report.rs"]
mod interaction_report;
use interaction_report::{action_state, form_state, link_url, session, write_report_if_requested};
