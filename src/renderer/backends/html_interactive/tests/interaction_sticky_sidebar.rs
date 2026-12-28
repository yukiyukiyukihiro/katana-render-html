use super::*;

#[test]
fn initial_fragment_keeps_top_sticky_sidebar_in_the_viewport() -> TestResult {
    assert_fragment_keeps_sticky_sidebar(STICKY_FRAGMENT_DOCUMENT)
}

#[test]
fn block_layout_keeps_top_sticky_sidebar_in_the_viewport() -> TestResult {
    assert_fragment_keeps_sticky_sidebar(BLOCK_STICKY_FRAGMENT_DOCUMENT)
}

fn assert_fragment_keeps_sticky_sidebar(html: &str) -> TestResult {
    let source = HtmlBrowserSource::new(html, "https://example.test/docs/index.html#s15")
        .map_err(to_string)?;
    let viewport = HtmlBrowserViewport::new(320, 240, 1.0).map_err(to_string)?;

    let session =
        super::super::super::HtmlInteractiveSession::start(source, viewport).map_err(to_string)?;

    assert!(session.scroll_geometry.scroll_y > 0.0);
    let frame = session.latest_frame().ok_or("missing sticky frame")?;
    assert!(
        frame_matching_rgb_pixels(frame, [15, 23, 42]) >= 80 * 200,
        "sticky sidebar disappeared after fragment scroll: scroll_y={}",
        session.scroll_geometry.scroll_y
    );
    Ok(())
}

#[test]
fn anonymized_fixture_keeps_sticky_sidebar_after_fragment_navigation() -> TestResult {
    let html = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/html/anonymized-requirements.html"
    ));
    let session = large_sticky_session(
        html,
        "https://example.test/docs/anonymized-requirements.html#s15",
    )?;
    let frame = session
        .latest_frame()
        .ok_or("missing anonymized sticky frame")?;
    let sidebar_pixels = frame_matching_rgb_pixels(frame, [15, 23, 42]);
    assert!(
        sidebar_pixels >= 100_000,
        "anonymized sticky sidebar disappeared after fragment scroll: scroll_y={}, sidebar_pixels={sidebar_pixels}",
        session.scroll_geometry.scroll_y
    );
    Ok(())
}

pub(super) fn large_sticky_session(
    html: &str,
    origin: &str,
) -> TestResult<super::super::super::HtmlInteractiveSession> {
    let source = HtmlBrowserSource::new(html, origin).map_err(to_string)?;
    let viewport = HtmlBrowserViewport::new(1_440, 900, 1.0).map_err(to_string)?;
    let session =
        super::super::super::HtmlInteractiveSession::start(source, viewport).map_err(to_string)?;

    assert!(session.scroll_geometry.scroll_y > 0.0);
    Ok(session)
}
