use super::*;

pub(super) fn required_frame(
    session: &HtmlInteractiveSession,
) -> Result<&HtmlBrowserFrame, HtmlBrowserError> {
    session
        .latest_frame()
        .ok_or(HtmlBrowserError::RuntimeNotStarted)
}

pub(super) fn assert_anchor_resize_frame(
    session: &HtmlInteractiveSession,
    viewport: HtmlBrowserViewport,
    expected_scroll: f32,
) -> TestResult {
    let frame = required_frame(session)?;
    let maximum_scroll = (frame.content_height.round() - viewport.logical_height()).max(0.0);
    assert_eq!(frame.generation, 2);
    assert_eq!(frame.viewport, viewport);
    assert_eq!(
        frame.pixels.len(),
        viewport.width as usize * viewport.height as usize * 4
    );
    assert_eq!(viewport.logical_width(), 160.0);
    assert_eq!(viewport.logical_height(), 200.0);
    assert!(frame.scroll_y.is_finite());
    assert!((frame.scroll_y - maximum_scroll).abs() < 1.0);
    assert_eq!(frame.scroll_y, expected_scroll);
    Ok(())
}

fn assert_noop_resize(
    session: &mut HtmlInteractiveSession,
    viewport: HtmlBrowserViewport,
) -> TestResult<HtmlBrowserFrame> {
    let initial = required_frame(session)?.clone();
    session.resize(viewport)?;
    let frame = required_frame(session)?;
    assert_eq!(frame.generation, initial.generation + 1);
    assert_eq!(frame.pixels, initial.pixels);
    assert_eq!(frame.scroll_y, initial.scroll_y);
    Ok(frame.clone())
}

fn assert_resized_pixels_match_refresh(
    session: &mut HtmlInteractiveSession,
    viewport: HtmlBrowserViewport,
    previous_generation: u64,
) -> TestResult {
    session.resize(viewport)?;
    let resized = required_frame(session)?.clone();
    assert_eq!(resized.generation, previous_generation + 1);
    assert_frame_fits_viewport(&resized, viewport);
    assert_logical_viewport_size(
        viewport,
        RESIZED_VIEWPORT_LOGICAL_WIDTH,
        RESIZED_VIEWPORT_LOGICAL_HEIGHT,
    );
    assert_refresh_matches_resized(session, &resized)
}

pub(super) fn assert_refresh_matches_resized(
    session: &mut HtmlInteractiveSession,
    resized: &HtmlBrowserFrame,
) -> TestResult {
    session.refresh_frame()?;
    let recomputed = required_frame(session)?;
    assert_eq!(recomputed.generation, resized.generation + 1);
    assert_eq!(recomputed.viewport, resized.viewport);
    assert_eq!(recomputed.pixels, resized.pixels);
    assert_eq!(recomputed.scroll_y, resized.scroll_y);
    assert_eq!(recomputed.content_height, resized.content_height);
    Ok(())
}

fn assert_intersection_resize_relayout(session: &mut HtmlInteractiveSession) -> TestResult {
    let resized = required_frame(session)?.clone();
    let resized_marker_height = marker_box_height(session)?;
    assert_eq!(resized_marker_height, 80.0);
    let callback_runs = session
        .runtime
        .observe_feature_state("window.__resizeIoRuns")
        .map_err(|error| HtmlBrowserError::RuntimeFailure { error })?;
    assert!(callback_runs.as_u64().is_some_and(|runs| runs > 0));

    session.refresh_frame()?;
    let refreshed = required_frame(session)?;
    assert_eq!(refreshed.pixels, resized.pixels);
    assert_eq!(refreshed.content_height, resized.content_height);
    assert_eq!(refreshed.scroll_y, resized.scroll_y);
    assert_eq!(marker_box_height(session)?, resized_marker_height);
    let retained_runs = session
        .runtime
        .observe_feature_state("window.__resizeIoRuns")
        .map_err(|error| HtmlBrowserError::RuntimeFailure { error })?;
    assert_eq!(retained_runs, callback_runs);
    Ok(())
}

#[test]
fn resize_preserves_frame_pixels_and_updates_dimensions_once() -> TestResult {
    let source = HtmlBrowserSource::new(
        "<main style='width:280px;height:360px;background:#dae8fc'><p>Resize</p></main>",
        "https://example.test/resize.html",
    )?;
    let initial_viewport = HtmlBrowserViewport::new(320, 240, 1.0)?;
    let mut session = HtmlInteractiveSession::start(source, initial_viewport)?;
    let unchanged = assert_noop_resize(&mut session, initial_viewport)?;
    let resized_viewport = HtmlBrowserViewport::new(360, 240, 2.0)?;
    assert_resized_pixels_match_refresh(&mut session, resized_viewport, unchanged.generation)?;
    Ok(())
}

#[test]
fn resize_relayouts_after_intersection_callback_mutates_the_dom() -> TestResult {
    let source = HtmlBrowserSource::new(
        "<div id=marker style='position:absolute;top:200px;height:40px'>Marker</div><script>window.__resizeIoRuns = 0; const marker = document.getElementById('marker'); new IntersectionObserver((entries) => { if (entries.some((entry) => entry.isIntersecting)) { window.__resizeIoRuns += 1; marker.style.height = '80px'; } }).observe(marker);</script>",
        "https://example.test/intersection-resize.html",
    )?;
    let initial_viewport = HtmlBrowserViewport::new(240, 80, 1.0)?;
    let mut session = HtmlInteractiveSession::start(source, initial_viewport)?;
    let initial_generation = required_frame(&session)?.generation;
    let initial_runs = session
        .runtime
        .observe_feature_state("window.__resizeIoRuns")
        .map_err(|error| HtmlBrowserError::RuntimeFailure { error })?;
    assert_eq!(initial_runs, 0);

    let resized_viewport = HtmlBrowserViewport::new(480, 640, 2.0)?;
    session.resize(resized_viewport)?;
    let frame = required_frame(&session)?;
    assert_eq!(frame.generation, initial_generation + 1);
    assert_eq!(frame.viewport, resized_viewport);
    assert_eq!(frame.pixels.len(), 480 * 640 * 4);
    assert_eq!(resized_viewport.logical_width(), 240.0);
    assert_eq!(resized_viewport.logical_height(), 320.0);
    assert_intersection_resize_relayout(&mut session)?;
    Ok(())
}
