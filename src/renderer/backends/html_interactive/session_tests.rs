use super::super::super::html_browser::HtmlBrowserFrame;
use super::*;
use crate::renderer::backends::html_interactive::types::LayoutResult;

type TestResult<T = ()> = Result<T, HtmlBrowserError>;
const TEST_VIEWPORT_WIDTH: u32 = 320;
const TEST_VIEWPORT_HEIGHT: u32 = 240;
const RESIZED_VIEWPORT_LOGICAL_WIDTH: f32 = 180.0;
const RESIZED_VIEWPORT_LOGICAL_HEIGHT: f32 = 120.0;

#[path = "session_resize_fractional_tests.rs"]
mod fractional_resize;

#[path = "session_frame_release_tests.rs"]
mod frame_release;

fn runtime_snapshot(session: &HtmlInteractiveSession) -> Result<String, HtmlBrowserError> {
    session
        .runtime
        .snapshot()
        .map_err(|error| HtmlBrowserError::RuntimeFailure {
            error: error.to_string(),
        })
}

fn set_retained_value(session: &mut HtmlInteractiveSession) -> TestResult {
    let node = session
        .runtime
        .node_for_element_id("target")
        .ok_or(HtmlBrowserError::RuntimeNotStarted)?;
    session
        .runtime
        .set_value(node.0, "retained")
        .map_err(|error| HtmlBrowserError::RuntimeFailure {
            error: error.to_string(),
        })
}

fn anchor_scroll_for_viewport(
    source: HtmlBrowserSource,
    viewport: HtmlBrowserViewport,
    anchor: &str,
) -> TestResult<(f32, f32)> {
    let mut reference = HtmlInteractiveSession::start(source, viewport)?;
    let layout = reference.layout()?;
    let anchor_y = layout
        .anchor_positions
        .get(anchor)
        .copied()
        .ok_or(HtmlBrowserError::RuntimeNotStarted)?;
    let maximum_scroll = (layout.content_height.round() - viewport.logical_height()).max(0.0);
    Ok((anchor_y.clamp(0.0, maximum_scroll), anchor_y))
}

pub(super) fn assert_frame_fits_viewport(frame: &HtmlBrowserFrame, viewport: HtmlBrowserViewport) {
    assert_eq!(frame.viewport, viewport);
    assert_eq!(
        frame.pixels.len(),
        viewport.width as usize * viewport.height as usize * 4
    );
}

fn assert_logical_viewport_size(
    viewport: HtmlBrowserViewport,
    logical_width: f32,
    logical_height: f32,
) {
    assert_eq!(viewport.logical_width(), logical_width);
    assert_eq!(viewport.logical_height(), logical_height);
}

fn marker_box_height(session: &mut HtmlInteractiveSession) -> TestResult<f32> {
    let marker = session
        .runtime
        .node_for_element_id("marker")
        .ok_or(HtmlBrowserError::RuntimeNotStarted)?;
    session
        .element_boxes
        .iter()
        .find(|element| element.node_id == marker.0)
        .map(|element| element.height)
        .ok_or(HtmlBrowserError::RuntimeNotStarted)
}

#[test]
fn raster_and_frame_failures_are_mapped_to_runtime_errors() -> TestResult {
    let source = HtmlBrowserSource::new("<p>frame</p>", "https://example.test/frame.html")?;
    let viewport = HtmlBrowserViewport::new(TEST_VIEWPORT_WIDTH, TEST_VIEWPORT_HEIGHT, 1.0)?;
    let mut session = HtmlInteractiveSession::start(source, viewport)?;

    assert!(session.rasterize("not an svg document").is_err());
    assert!(
        session
            .rasterize("<svg xmlns='http://www.w3.org/2000/svg' width='1' height='1'/>")
            .is_err()
    );
    assert!(matches!(
        session.resize(HtmlBrowserViewport {
            width: 0,
            height: TEST_VIEWPORT_HEIGHT,
            device_scale_factor: 1.0,
        }),
        Err(HtmlBrowserError::InvalidViewport)
    ));
    let layout = empty_viewport_layout(session.viewport);
    assert!(session.store_frame(layout, vec![0]).is_err());
    Ok(())
}

fn empty_viewport_layout(viewport: HtmlBrowserViewport) -> LayoutResult {
    LayoutResult {
        svg: String::new(),
        generated_clip_provenance: crate::markdown::svg_rasterize::GeneratedClipProvenance::default(
        ),
        generated_html_text_provenance: Default::default(),
        hit_targets: Vec::new(),
        element_boxes: Vec::new(),
        anchor_positions: HashMap::new(),
        content_width: viewport.logical_width(),
        content_height: viewport.logical_height(),
        viewport_overflow: (
            crate::HtmlBrowserOverflowPolicy::Auto,
            crate::HtmlBrowserOverflowPolicy::Auto,
        ),
    }
}

#[test]
fn resize_resolves_anchor_clamps_scroll_and_keeps_runtime_dom() -> TestResult {
    let source = HtmlBrowserSource::new(
        "<main style='height:900px'><p style='margin:0'>many words resize the preceding content and move the target anchor across viewport widths in this retained document</p><div id=target style='margin-top:720px'>Target</div></main>",
        "https://example.test/anchor.html",
    )?;
    let initial_viewport = HtmlBrowserViewport::new(320, 160, 1.0)?;
    let mut session = HtmlInteractiveSession::start(source.clone(), initial_viewport)?;
    let (_, initial_anchor) =
        anchor_scroll_for_viewport(source.clone(), initial_viewport, "target")?;
    set_retained_value(&mut session)?;
    session.resize_anchor = Some("target".to_string());
    session.scroll_geometry.scroll_y = 10_000.0;

    let resized_viewport = HtmlBrowserViewport::new(320, 400, 2.0)?;
    let (expected_scroll, resized_anchor) =
        anchor_scroll_for_viewport(source, resized_viewport, "target")?;
    assert!((initial_anchor - resized_anchor).abs() > 1.0);
    assert!(
        expected_scroll < resized_anchor.round(),
        "expected anchor-clamped scroll {expected_scroll} to precede rounded anchor {resized_anchor} (rounded {})",
        resized_anchor.round()
    );
    session.resize(resized_viewport)?;
    assert_anchor_resize_frame(&session, resized_viewport, expected_scroll)?;
    let snapshot = runtime_snapshot(&session)?;
    assert!(snapshot.contains("value=\"retained\""));
    Ok(())
}

#[path = "session_resize_frame_tests.rs"]
mod resize_frame;
use resize_frame::assert_anchor_resize_frame;
use resize_frame::{assert_refresh_matches_resized, required_frame};
