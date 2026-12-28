use super::*;

fn scroll_source() -> TestResult<HtmlBrowserSource> {
    HtmlBrowserSource::new(SCROLL_FIXTURE, SOURCE_ORIGIN).map_err(|error| error.to_string())
}

pub(super) fn open_scroll_session(scale: f32) -> TestResult<HtmlBrowserSession> {
    HtmlBrowserSession::new(scroll_source()?, viewport_for_scale(scale)?)
        .map_err(|error| error.to_string())
}

pub(super) fn required_metrics(
    session: &HtmlBrowserSession,
) -> TestResult<&HtmlBrowserScrollMetrics> {
    session
        .latest_scroll_metrics()
        .ok_or_else(|| "committed scroll metrics must exist".to_string())
}

pub(super) fn pixel(
    frame: &HtmlBrowserFrame,
    x: u32,
    y: u32,
) -> TestResult<[u8; RGBA_BYTES as usize]> {
    let index = ((y * frame.viewport.width + x) * RGBA_BYTES) as usize;
    frame
        .pixels
        .get(index..index + RGBA_BYTES as usize)
        .ok_or_else(|| format!("missing RGBA pixel at ({x},{y})"))?
        .try_into()
        .map_err(|_| "RGBA pixel must have four bytes".to_string())
}

#[test]
fn dpr_table_preserves_css_metrics_scroll_and_fixed_pixels() -> TestResult {
    for scale in [1.0_f32, 2.0_f32] {
        let mut session = open_scroll_session(scale)?;
        assert_initial_dpr_state(&session, scale)?;
        consume_and_scroll(&mut session, scale)?;
        assert_scrolled_dpr_state(&session, scale)?;
    }
    Ok(())
}

fn assert_initial_dpr_state(session: &HtmlBrowserSession, scale: f32) -> TestResult {
    let (frame, metrics) = session
        .latest_frame_with_metrics()
        .ok_or_else(|| "initial frame and metrics must be paired".to_string())?;

    assert_initial_geometry(frame, metrics);
    assert_initial_scroll_state(frame, metrics, scale)?;
    Ok(())
}

fn assert_initial_geometry(frame: &HtmlBrowserFrame, metrics: &HtmlBrowserScrollMetrics) {
    assert_eq!(frame.viewport.logical_width(), LOGICAL_WIDTH);
    assert_eq!(frame.viewport.logical_height(), LOGICAL_HEIGHT);
    assert_eq!(frame.generation, metrics.generation);
    assert_eq!(metrics.viewport_width, LOGICAL_WIDTH);
    assert_eq!(metrics.viewport_height, LOGICAL_HEIGHT);
    assert_eq!(metrics.content_width, 800.0);
    assert_eq!(metrics.content_height, 600.0);
}

fn assert_initial_scroll_state(
    frame: &HtmlBrowserFrame,
    metrics: &HtmlBrowserScrollMetrics,
    scale: f32,
) -> TestResult {
    assert_eq!(metrics.scroll_x, 0.0);
    assert_eq!(metrics.scroll_y, 0.0);
    assert_eq!(
        pixel(frame, (4.0 * scale) as u32, (4.0 * scale) as u32)?,
        BLUE
    );
    Ok(())
}

pub(super) fn consume_and_scroll(session: &mut HtmlBrowserSession, scale: f32) -> TestResult {
    session
        .take_frame_update_with_metrics()
        .ok_or("initial update missing")?;
    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: CSS_SCROLL_DELTA_X * scale,
            delta_y: CSS_SCROLL_DELTA_Y * scale,
        })
        .map_err(|error| error.to_string())?;
    Ok(())
}

fn assert_scrolled_dpr_state(session: &HtmlBrowserSession, scale: f32) -> TestResult {
    let (frame, metrics) = session
        .latest_frame_with_metrics()
        .ok_or_else(|| "scrolled frame and metrics must be paired".to_string())?;
    assert_eq!(metrics.scroll_x, 400.0);
    assert_eq!(metrics.scroll_y, 300.0);
    assert_eq!(
        pixel(frame, (4.0 * scale) as u32, (4.0 * scale) as u32)?,
        BLUE
    );
    Ok(())
}

#[test]
fn physical_scroll_delta_commits_css_offsets_and_clamps_both_axes() -> TestResult {
    let mut session = open_scroll_session(DEVICE_SCALE_FACTOR)?;
    let initial_generation = required_metrics(&session)?.generation;
    let fixed_before = pixel(session.latest_frame().ok_or("initial frame missing")?, 8, 8)?;
    assert_eq!(fixed_before, BLUE);
    session
        .take_frame_update_with_metrics()
        .ok_or("initial update missing")?;

    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: PHYSICAL_SCROLL_DELTA_X,
            delta_y: PHYSICAL_SCROLL_DELTA_Y,
        })
        .map_err(|error| error.to_string())?;
    let (frame, metrics) = session
        .latest_frame_with_metrics()
        .ok_or_else(|| "scrolled frame and metrics must be paired".to_string())?;
    assert!(frame.generation > initial_generation);
    assert_eq!(metrics.generation, frame.generation);
    assert_eq!(metrics.scroll_x, 400.0);
    assert_eq!(metrics.scroll_y, 300.0);
    assert_eq!(metrics.max_scroll_x(), 480.0);
    assert_eq!(metrics.max_scroll_y(), 360.0);
    assert_eq!(pixel(frame, 8, 8)?, fixed_before);
    Ok(())
}

#[test]
fn close_clears_committed_metrics_with_frame() -> TestResult {
    let mut session = open_scroll_session(DEVICE_SCALE_FACTOR)?;
    assert!(session.latest_frame_with_metrics().is_some());
    session.close().map_err(|error| error.to_string())?;
    assert!(session.latest_frame().is_none());
    assert!(session.latest_scroll_metrics().is_none());
    assert!(session.latest_frame_with_metrics().is_none());
    Ok(())
}
