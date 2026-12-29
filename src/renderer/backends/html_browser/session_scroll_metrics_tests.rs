use super::super::HtmlBrowserOverflowPolicy;
use super::*;

#[path = "session_scroll_extent_tests.rs"]
mod extent_tests;
#[path = "session_scroll_root_clip_tests.rs"]
mod root_clip_tests;
#[path = "session_scroll_target_tests.rs"]
mod target_tests;

type TestResult<T = ()> = Result<T, String>;

const PHYSICAL_HEIGHT: u32 = 480;
const DEVICE_SCALE_FACTOR: f32 = 2.0;
const LOGICAL_WIDTH: f32 = 320.0;
const LOGICAL_HEIGHT: f32 = 240.0;
const CSS_SCROLL_DELTA_X: f32 = 400.0;
const CSS_SCROLL_DELTA_Y: f32 = 300.0;
const PHYSICAL_SCROLL_DELTA_X: f32 = 800.0;
const PHYSICAL_SCROLL_DELTA_Y: f32 = 600.0;
const TARGET_VIEWPORT_X: f32 = 40.0;
const TARGET_VIEWPORT_Y: f32 = 40.0;
const TARGET_CONTENT_X: f32 = 430.0;
const TARGET_CONTENT_Y: f32 = 325.0;
const RESIZED_PHYSICAL_WIDTH: u32 = 1600;
const SOURCE_ORIGIN: &str = "https://example.test/scroll.html";
const RGBA_BYTES: u32 = 4;
const BLUE: [u8; 4] = [0, 0, 255, 255];
const RED: [u8; 4] = [255, 0, 0, 255];
const SCROLL_FIXTURE: &str = r#"
    <!doctype html>
    <html>
      <body style="margin:0;overflow:scroll;background:white">
        <div id="fixed" style="position:fixed;left:4px;top:4px;width:10px;height:10px;background:blue"></div>
        <button id="target" style="position:absolute;left:420px;top:320px;width:40px;height:40px;background:blue" onclick="this.style.background='red'">target</button>
        <div style="width:800px;height:600px"></div>
      </body>
    </html>
"#;

#[derive(Clone, Copy)]
struct RootClipCase {
    label: &'static str,
    html_overflow: &'static str,
    body_overflow: &'static str,
    expected_x: HtmlBrowserOverflowPolicy,
    expected_y: HtmlBrowserOverflowPolicy,
}

const ROOT_CLIP_CASES: [RootClipCase; 4] = [
    RootClipCase {
        label: "html single-axis",
        html_overflow: "overflow-x:clip;overflow-y:visible",
        body_overflow: "overflow:visible",
        expected_x: HtmlBrowserOverflowPolicy::Hidden,
        expected_y: HtmlBrowserOverflowPolicy::Auto,
    },
    RootClipCase {
        label: "html both-axis",
        html_overflow: "overflow:clip",
        body_overflow: "overflow:visible",
        expected_x: HtmlBrowserOverflowPolicy::Hidden,
        expected_y: HtmlBrowserOverflowPolicy::Hidden,
    },
    RootClipCase {
        label: "body single-axis propagated",
        html_overflow: "overflow:visible",
        body_overflow: "overflow-x:clip;overflow-y:visible",
        expected_x: HtmlBrowserOverflowPolicy::Hidden,
        expected_y: HtmlBrowserOverflowPolicy::Auto,
    },
    RootClipCase {
        label: "body both-axis propagated",
        html_overflow: "overflow:visible",
        body_overflow: "overflow:clip",
        expected_x: HtmlBrowserOverflowPolicy::Hidden,
        expected_y: HtmlBrowserOverflowPolicy::Hidden,
    },
];

fn viewport_for_scale(scale: f32) -> TestResult<HtmlBrowserViewport> {
    HtmlBrowserViewport::new(
        (LOGICAL_WIDTH * scale) as u32,
        (LOGICAL_HEIGHT * scale) as u32,
        scale,
    )
    .map_err(|error| error.to_string())
}

pub(super) fn pixel_at_content_css(
    session: &HtmlBrowserSession,
    content_x: f32,
    content_y: f32,
) -> TestResult<[u8; RGBA_BYTES as usize]> {
    let (frame, metrics) = session
        .latest_frame_with_metrics()
        .ok_or_else(|| "frame and scroll metrics must be paired".to_string())?;
    if frame.generation != metrics.generation {
        return Err("frame and scroll metrics must have the same generation".to_string());
    }

    let scale = frame.viewport.device_scale_factor;
    let physical_x = (content_x - metrics.scroll_x) * scale;
    let physical_y = (content_y - metrics.scroll_y) * scale;
    if !physical_x.is_finite() || !physical_y.is_finite() || physical_x < 0.0 || physical_y < 0.0 {
        return Err("content CSS coordinate must map inside the physical frame".to_string());
    }

    pixel(frame, physical_x.floor() as u32, physical_y.floor() as u32)
}

#[test]
fn pending_update_consumption_is_shared_and_hidden_x_rejects_user_scroll() -> TestResult {
    let source = HtmlBrowserSource::new(
        SCROLL_FIXTURE.replace("overflow:scroll", "overflow-x:hidden;overflow-y:scroll"),
        SOURCE_ORIGIN,
    )
    .map_err(|error| error.to_string())?;
    let mut session = HtmlBrowserSession::new(source, viewport_for_scale(DEVICE_SCALE_FACTOR)?)
        .map_err(|error| error.to_string())?;
    session
        .take_frame_update_with_metrics()
        .ok_or("initial update missing")?;

    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: PHYSICAL_SCROLL_DELTA_X,
            delta_y: PHYSICAL_SCROLL_DELTA_Y,
        })
        .map_err(|error| error.to_string())?;
    let metrics = required_metrics(&session)?;
    assert_eq!(metrics.overflow_x, HtmlBrowserOverflowPolicy::Hidden);
    assert_eq!(metrics.overflow_y, HtmlBrowserOverflowPolicy::Scroll);
    assert_eq!(metrics.scroll_x, 0.0);
    assert_eq!(metrics.scroll_y, 300.0);
    assert!(session.take_frame_update().is_some());
    assert!(session.take_frame_update_with_metrics().is_none());
    Ok(())
}

#[path = "session_scroll_metrics_dpr_initial_tests.rs"]
mod dpr_initial;
use dpr_initial::{consume_and_scroll, open_scroll_session};
use dpr_initial::{pixel, required_metrics};
