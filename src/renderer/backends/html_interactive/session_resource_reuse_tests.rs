use super::*;
use crate::renderer::backends::html_subresources::resource_audit::{Inventory, ResourceAuditScope};
use image::{Rgba, RgbaImage};
use std::path::Path;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const HTML: &str = r#"<!doctype html><link rel="stylesheet" href="style.css">
<div id="panel"></div><img src="image.png" width="16" height="16">
<p id="state">initial</p><script>window.resourceSentinel = 37;</script><div id="tail"></div>"#;
const RGBA_CHANNELS: usize = 4;
const TAIL_HEIGHT_PX: usize = 512;
const SMALL_SCROLL_DELTA: f32 = 1.0;
const EXPECTED_RESOURCE_COUNT: usize = 2;
const INITIAL_SENTINEL: i32 = 37;
const RETAINED_SENTINEL: i32 = 91;
const GREEN: [u8; RGBA_CHANNELS] = [0, 160, 0, 255];
const BLUE: [u8; RGBA_CHANNELS] = [0, 0, 255, 255];
const RED: [u8; RGBA_CHANNELS] = [255, 0, 0, 255];

fn css(root: &Path, color: &str) -> TestResult {
    std::fs::write(
        root.join("style.css"),
        format!(
            "html,body{{margin:0}} #panel{{width:16px;height:16px;background:{color}}} #tail{{height:{TAIL_HEIGHT_PX}px}}"
        ),
    )?;
    Ok(())
}

fn assert_initial_inventory(inventory: Inventory, root: &Path) -> TestResult {
    assert!(inventory.complete, "{}", inventory.reason);
    let requests = inventory.requests.as_array().ok_or("missing requests")?;
    assert_eq!(requests.len(), EXPECTED_RESOURCE_COUNT);
    for name in ["style.css", "image.png"] {
        let expected =
            url::Url::from_file_path(root.join(name)).map_err(|()| "invalid resource URL")?;
        assert!(
            requests
                .iter()
                .any(|row| row["url"].as_str() == Some(expected.as_str()))
        );
    }
    Ok(())
}

fn retain_runtime_state(session: &mut HtmlInteractiveSession) -> TestResult {
    let initial = session
        .runtime
        .observe_feature_state("window.resourceSentinel")?;
    assert_eq!(initial, INITIAL_SENTINEL);
    let text = session
        .runtime
        .observe_feature_state("document.getElementById('state').textContent")?;
    assert_eq!(text, "initial");
    let changed = session.runtime.observe_feature_state(
        "(window.resourceSentinel = 91, document.getElementById('state').textContent = 'retained', true)",
    )?;
    assert_eq!(changed, true);
    Ok(())
}

#[test]
fn resize_keeps_external_script_and_iframe_until_reopen() -> TestResult {
    let fixture = tempfile::tempdir()?;
    let root = fixture.path();
    let html =
        r#"<!doctype html><iframe id=frame src=frame.html></iframe><script src=app.js></script>"#;
    let origin =
        url::Url::from_file_path(root.join("index.html")).map_err(|()| "invalid fixture origin")?;
    let source = HtmlBrowserSource::new(html, origin.as_str())?;
    let initial = HtmlBrowserViewport::new(100, 80, 1.0)?;
    let resized = HtmlBrowserViewport::new(120, 80, 1.0)?;

    write_external_resources(root, "first")?;
    let mut session = HtmlInteractiveSession::start(source.clone(), initial)?;
    assert_external_resource_versions(&mut session, "first")?;

    write_external_resources(root, "second")?;
    let retained_audit = ResourceAuditScope::start();
    session.resize(resized)?;
    assert_external_resource_versions(&mut session, "first")?;
    let retained = audit(retained_audit, root, "external-retained-audit")?;
    assert!(retained.complete, "{}", retained.reason);
    assert_eq!(retained.requests.as_array().map(Vec::len), Some(0));

    let mut fresh = HtmlInteractiveSession::start(source, resized)?;
    assert_external_resource_versions(&mut fresh, "second")
}

fn write_external_resources(root: &Path, version: &str) -> TestResult {
    std::fs::write(
        root.join("app.js"),
        format!("window.externalVersion = '{version}';"),
    )?;
    std::fs::write(
        root.join("frame.html"),
        format!("<p id=frame-version>{version}</p>"),
    )?;
    Ok(())
}

fn assert_external_resource_versions(
    session: &mut HtmlInteractiveSession,
    expected: &str,
) -> TestResult {
    let script_version = session
        .runtime
        .observe_feature_state("window.externalVersion")?;
    assert_eq!(script_version, expected);
    let frame_version = session.runtime.observe_feature_state(
        "document.getElementById('frame').contentDocument.getElementById('frame-version').textContent",
    )?;
    assert_eq!(frame_version, expected);
    Ok(())
}

#[path = "session_resource_reuse_scroll_retained_tests.rs"]
mod scroll_retained;
use scroll_retained::audit;
