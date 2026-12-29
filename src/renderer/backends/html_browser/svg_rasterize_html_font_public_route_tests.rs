use super::{
    HtmlBrowserSession, HtmlBrowserSessionState, HtmlBrowserSource, HtmlBrowserViewport,
    HtmlRuntime,
};
use katana_svg_engine::markdown::svg_rasterize::{
    FontRasterObservationScope as Scope, SvgRasterizeOps,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use tiny_skia::BYTES_PER_PIXEL;

#[path = "svg_rasterize_html_font_public_route_phases.rs"]
mod phases;

const FIXTURE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/html/interaction-fidelity.html"
));
const FIXTURE_WIDTH: u32 = 1280;
const FIXTURE_HEIGHT: u32 = 900;

fn pixel_sha(pixels: &[u8]) -> String {
    Sha256::digest(pixels)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn record_phase(phase: &str, session: &HtmlBrowserSession, observer: &Scope) -> Result<(), String> {
    assert_eq!(session.state(), HtmlBrowserSessionState::Active);
    let frame = session.latest_frame().ok_or("fixture frame missing")?;
    assert_eq!((frame.viewport.width, frame.viewport.height), (1280, 900));
    assert_eq!(frame.pixels.len(), 1280 * 900 * 4);
    let (rgba, _) = frame.pixels.as_chunks::<BYTES_PER_PIXEL>();
    assert!(rgba.iter().any(|pixel| pixel[3] > 0));
    let snapshot = observer.snapshot();
    let (counts, selections) = route_events(snapshot.events());
    assert!(snapshot.complete(), "observer evidence must be complete");
    println!(
        "KRR_PUBLIC_FIXTURE_FONT_ROUTES {}",
        serde_json::json!({
            "phase": phase, "eventCounts": counts, "selectorCount": selections.len(),
            "usvgSelectorsObserved": !selections.is_empty(), "selections": selections,
            "events": snapshot.events(), "dropped": 0,
            "generation": frame.generation, "scrollY": frame.scroll_y,
            "contentHeight": frame.content_height, "pixelSha256": pixel_sha(&frame.pixels),
            "operationCounters": snapshot.operation_counters(),
            "timingAcceptance": false,
        })
    );
    Ok(())
}

fn route_events(events: &[serde_json::Value]) -> (BTreeMap<String, usize>, Vec<serde_json::Value>) {
    let mut counts = BTreeMap::<String, usize>::new();
    let mut selections = Vec::new();
    for event in events {
        let key = serde_json::json!([event["stage"], event["route"], event["reason"]]).to_string();
        *counts.entry(key).or_default() += 1;
        if event["stage"] == "selector" {
            selections.push(event.clone());
        }
    }
    (counts, selections)
}

#[path = "svg_rasterize_html_font_public_route_fixture_phases_tests.rs"]
mod fixture_phases;
