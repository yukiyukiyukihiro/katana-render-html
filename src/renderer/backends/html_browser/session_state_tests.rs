use super::tests::{test_source, viewport};
use super::*;

type TestResult<T = ()> = Result<T, String>;
const TEST_VIEWPORT_WIDTH: u32 = 160;
const TEST_VIEWPORT_HEIGHT: u32 = 120;
const TEST_POINTER_COORDINATE: f32 = 20.0;

#[test]
fn session_creation_rejects_invalid_viewport_before_starting_runtime() -> TestResult {
    let source = test_source("https://example.test/invalid-viewport.html")?;
    let viewport = HtmlBrowserViewport {
        width: 0,
        height: TEST_VIEWPORT_HEIGHT,
        device_scale_factor: 1.0,
    };
    assert!(matches!(
        HtmlBrowserSession::new(source, viewport),
        Err(HtmlBrowserError::InvalidViewport)
    ));
    Ok(())
}

#[test]
fn session_creation_rejects_overflowing_logical_viewport() -> TestResult {
    let source =
        HtmlBrowserSource::new("<style>html{display:none}</style>", "https://example.test/")
            .map_err(|error| error.to_string())?;
    let viewport = HtmlBrowserViewport::new(1, 1, f32::MIN_POSITIVE / 16.0)
        .map_err(|error| error.to_string())?;
    assert!(viewport.logical_width().is_infinite());
    assert!(viewport.logical_height().is_infinite());
    let result = HtmlBrowserSession::new(source, viewport);
    assert!(
        matches!(result, Err(HtmlBrowserError::InvalidViewport)),
        "{result:?}"
    );
    Ok(())
}

#[test]
fn session_creation_revalidates_mutated_source() -> TestResult {
    let mut source = test_source("https://example.test/oversized.html")?;
    let max = super::super::HTML_BROWSER_MAX_SOURCE_BYTES;
    source.raw_html = "x".repeat(max + 1);
    assert!(matches!(
        HtmlBrowserSession::new(source, viewport(TEST_VIEWPORT_WIDTH, TEST_VIEWPORT_HEIGHT)?),
        Err(HtmlBrowserError::SourceTooLarge { actual_bytes, max_bytes })
            if actual_bytes == max + 1 && max_bytes == max
    ));
    Ok(())
}

fn assert_missing_runtime_and_closed_state(session: &mut HtmlBrowserSession) -> TestResult {
    let initial = session
        .latest_frame()
        .cloned()
        .ok_or_else(|| "initial frame must exist".to_string())?;
    session.interactive = None;
    assert_eq!(
        session.advance_time(std::time::Duration::from_millis(1)),
        Err(HtmlBrowserError::RuntimeNotStarted)
    );
    assert_eq!(
        session.dispatch_input(HtmlBrowserInput::Focus { focused: true }),
        Err(HtmlBrowserError::RuntimeNotStarted)
    );
    assert_eq!(
        session.sync_interactive_state(),
        Err(HtmlBrowserError::RuntimeNotStarted)
    );
    session.close().map_err(|error| error.to_string())?;
    assert_eq!(
        session.accept_frame(initial),
        Err(HtmlBrowserError::SessionClosed)
    );
    Ok(())
}

#[test]
fn close_releases_owned_source_frame_and_pending_navigation() -> TestResult {
    let mut session = HtmlBrowserSession::new(
        test_source("https://example.test/close.html")?,
        viewport(TEST_VIEWPORT_WIDTH, TEST_VIEWPORT_HEIGHT)?,
    )
    .map_err(|error| error.to_string())?;
    assert!(!session.source().raw_html.is_empty());
    assert!(session.latest_frame().is_some());
    session.pending_navigation = Some(
        HtmlBrowserNavigationEvent::new("https://example.test/next.html")
            .map_err(|error| error.to_string())?,
    );

    session.close().map_err(|error| error.to_string())?;

    assert!(session.source().raw_html.is_empty());
    assert_eq!(session.source().raw_html.capacity(), 0);
    assert!(session.latest_frame().is_none());
    assert!(session.take_frame_update().is_none());
    assert!(session.take_navigation().is_none());
    session.close().map_err(|error| error.to_string())?;
    Ok(())
}

#[path = "session_state_frame_rejects_tests.rs"]
mod frame_rejects;
