use super::*;

const CLAMP_PHYSICAL_WIDTH: u32 = 1120;
const CLAMP_PHYSICAL_HEIGHT: u32 = 920;
const CLAMP_LOGICAL_WIDTH: f32 = 560.0;
const CLAMP_LOGICAL_HEIGHT: f32 = 460.0;
const CLAMP_SCROLL_X: f32 = 240.0;
const CLAMP_SCROLL_Y: f32 = 140.0;
const CONTENT_WIDTH: f32 = 800.0;
const CONTENT_HEIGHT: f32 = 600.0;

#[test]
fn diagonal_scroll_resize_clamps_both_axes_and_preserves_target() -> TestResult {
    let mut session = open_scroll_session(DEVICE_SCALE_FACTOR)?;
    consume_and_scroll(&mut session, DEVICE_SCALE_FACTOR)?;
    let metrics = required_metrics(&session)?;
    assert_eq!(
        (metrics.scroll_x, metrics.scroll_y),
        (CSS_SCROLL_DELTA_X, CSS_SCROLL_DELTA_Y)
    );
    click_target(&mut session)?;
    let previous = required_metrics(&session)?.generation;
    let viewport = HtmlBrowserViewport::new(
        CLAMP_PHYSICAL_WIDTH,
        CLAMP_PHYSICAL_HEIGHT,
        DEVICE_SCALE_FACTOR,
    )
    .map_err(|error| error.to_string())?;
    session
        .resize(viewport)
        .map_err(|error| error.to_string())?;
    assert_diagonal_resize(&session, viewport, previous)?;
    assert_eq!(
        pixel_at_content_css(&session, TARGET_CONTENT_X, TARGET_CONTENT_Y)?,
        RED
    );
    Ok(())
}

fn assert_diagonal_resize(
    session: &HtmlBrowserSession,
    viewport: HtmlBrowserViewport,
    previous: u64,
) -> TestResult {
    let (frame, metrics) = session
        .latest_frame_with_metrics()
        .ok_or("resized update missing")?;
    assert_eq!(frame.generation, metrics.generation);
    assert!(frame.generation > previous);
    assert_eq!(frame.viewport, viewport);
    assert_eq!(frame.scroll_y, CLAMP_SCROLL_Y);
    assert_eq!(frame.content_height, CONTENT_HEIGHT);
    assert_eq!(
        (viewport.logical_width(), viewport.logical_height()),
        (CLAMP_LOGICAL_WIDTH, CLAMP_LOGICAL_HEIGHT)
    );
    assert_eq!(
        (metrics.viewport_width, metrics.viewport_height),
        (CLAMP_LOGICAL_WIDTH, CLAMP_LOGICAL_HEIGHT)
    );
    assert_diagonal_scroll_metrics(metrics);
    Ok(())
}

fn assert_diagonal_scroll_metrics(metrics: &HtmlBrowserScrollMetrics) {
    assert_eq!(
        (metrics.content_width, metrics.content_height),
        (CONTENT_WIDTH, CONTENT_HEIGHT)
    );
    assert_eq!(
        (metrics.max_scroll_x(), metrics.max_scroll_y()),
        (CLAMP_SCROLL_X, CLAMP_SCROLL_Y)
    );
    assert_eq!(
        (metrics.scroll_x, metrics.scroll_y),
        (CLAMP_SCROLL_X, CLAMP_SCROLL_Y)
    );
}

#[path = "session_scroll_target_resize_tests.rs"]
mod resize_tests;
use resize_tests::click_target;
