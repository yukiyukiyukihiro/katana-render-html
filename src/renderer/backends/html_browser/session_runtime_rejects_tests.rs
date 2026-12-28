use super::*;

#[test]
fn session_navigates_by_replacing_its_in_process_runtime() -> TestResult {
    let mut session = start_session("https://example.test/a.html")?;
    let _ = session.take_frame_update();

    session
        .navigate(
            HtmlBrowserNavigation::new(test_source("https://example.test/b.html")?)
                .map_err(|error| error.to_string())?,
        )
        .map_err(|error| error.to_string())?;

    assert_eq!(
        session.source().origin.as_str(),
        "https://example.test/b.html"
    );
    assert_eq!(
        session
            .take_frame_update()
            .map(|frame| frame.origin.as_str()),
        Some("https://example.test/b.html")
    );
    Ok(())
}

#[test]
fn closed_session_rejects_runtime_operations() -> TestResult {
    let mut session = start_session("https://example.test/a.html")?;
    session.close().map_err(|error| error.to_string())?;

    assert_eq!(session.state(), HtmlBrowserSessionState::Closed);
    assert!(!session.has_in_process_runtime());
    assert_eq!(
        session.refresh_frame(),
        Err(HtmlBrowserError::SessionClosed)
    );
    assert_eq!(
        super::super::shared_input_test_support::dispatch_primary_click(
            &mut session,
            TEST_POINTER_COORDINATE,
        )
        .err(),
        Some(HtmlBrowserError::SessionClosed.to_string())
    );
    Ok(())
}

#[test]
fn session_rejects_invalid_source_missing_runtime_and_invalid_frames() -> TestResult {
    let mut session = start_session("https://example.test/a.html")?;
    assert_invalid_navigation_is_rejected(&mut session)?;
    assert_frame_invariants(&mut session)?;
    assert_missing_runtime_is_rejected(&mut session)?;
    Ok(())
}

#[test]
fn session_close_rejects_every_public_runtime_operation() -> TestResult {
    let mut session = start_session("https://example.test/a.html")?;
    session.close().map_err(|error| error.to_string())?;

    assert_eq!(
        session.navigate(
            HtmlBrowserNavigation::new(test_source("https://example.test/b.html")?)
                .map_err(|error| error.to_string())?,
        ),
        Err(HtmlBrowserError::SessionClosed)
    );
    assert_eq!(
        session.resize(viewport(TEST_VIEWPORT_WIDTH, TEST_VIEWPORT_HEIGHT)?),
        Err(HtmlBrowserError::SessionClosed)
    );
    assert_eq!(
        session.refresh_frame(),
        Err(HtmlBrowserError::SessionClosed)
    );
    assert_eq!(
        session.dispatch_input(HtmlBrowserInput::Focus { focused: true }),
        Err(HtmlBrowserError::SessionClosed)
    );
    Ok(())
}

#[test]
fn session_reports_runtime_start_failure_during_navigation() -> TestResult {
    let mut session = start_session("https://example.test/a.html")?;
    let source =
        HtmlBrowserSource::new("<script>const = ;</script>", "https://example.test/b.html")
            .map_err(|error| error.to_string())?;
    let navigation = HtmlBrowserNavigation::new(source).map_err(|error| error.to_string())?;

    assert!(matches!(
        session.navigate(navigation),
        Err(HtmlBrowserError::RuntimeFailure { .. })
    ));
    assert_eq!(session.state(), HtmlBrowserSessionState::Closed);
    assert!(!session.has_in_process_runtime());
    assert!(session.latest_frame().is_none());
    assert!(session.take_frame_update().is_none());
    assert!(session.take_navigation().is_none());
    assert_eq!(
        session.refresh_frame(),
        Err(HtmlBrowserError::SessionClosed)
    );
    assert_eq!(
        session.dispatch_input(HtmlBrowserInput::Focus { focused: true }),
        Err(HtmlBrowserError::SessionClosed)
    );
    Ok(())
}

fn assert_invalid_navigation_is_rejected(session: &mut HtmlBrowserSession) -> TestResult {
    let mut invalid_source = test_source("https://example.test/b.html")?;
    invalid_source.raw_html = "x".repeat(HTML_BROWSER_MAX_SOURCE_BYTES + 1);
    assert!(matches!(
        session.navigate(HtmlBrowserNavigation {
            source: invalid_source
        }),
        Err(HtmlBrowserError::SourceTooLarge { .. })
    ));
    Ok(())
}

fn assert_missing_runtime_is_rejected(session: &mut HtmlBrowserSession) -> TestResult {
    session.interactive = None;
    assert_eq!(
        session.refresh_frame(),
        Err(HtmlBrowserError::RuntimeNotStarted)
    );
    assert_eq!(
        session.resize(viewport(TEST_VIEWPORT_WIDTH, TEST_VIEWPORT_HEIGHT)?),
        Err(HtmlBrowserError::RuntimeNotStarted)
    );
    Ok(())
}

pub(super) fn start_session(origin: &str) -> TestResult<HtmlBrowserSession> {
    HtmlBrowserSession::new(
        test_source(origin)?,
        viewport(TEST_VIEWPORT_WIDTH, TEST_VIEWPORT_HEIGHT)?,
    )
    .map_err(|error| error.to_string())
}
