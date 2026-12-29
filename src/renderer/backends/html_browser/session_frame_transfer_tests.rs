use super::super::{
    HtmlBrowserInput, HtmlBrowserSessionState, HtmlBrowserSource, HtmlBrowserViewport,
};
use super::{HtmlBrowserError, HtmlBrowserFrame, HtmlBrowserSession, HtmlInteractiveSession};
use crate::HtmlBrowserOrigin;

type TestResult<T = ()> = Result<T, String>;

const ORIGIN: &str = "https://example.test/frame-transfer.html";
const INITIAL_WIDTH: u32 = 80;
const RESIZED_WIDTH: u32 = INITIAL_WIDTH * 2;
const HEIGHT: u32 = 60;
const POINTER_COORDINATE: f32 = 20.0;
const HTML: &str = "<body style='margin:0;background:red;height:200px'></body>";

#[derive(Clone, Copy, Debug)]
enum Rejection {
    Stale,
    OriginMismatch,
    Closed,
}

fn viewport(width: u32) -> TestResult<HtmlBrowserViewport> {
    HtmlBrowserViewport::new(width, HEIGHT, 1.0).map_err(|error| error.to_string())
}

fn unpublished_session_at(html: &str, origin: &str) -> TestResult<HtmlBrowserSession> {
    let source = HtmlBrowserSource::new(html, origin).map_err(|error| error.to_string())?;
    let viewport = viewport(INITIAL_WIDTH)?;
    let interactive = HtmlInteractiveSession::start(source.clone(), viewport)
        .map_err(|error| error.to_string())?;
    Ok(HtmlBrowserSession {
        source,
        viewport,
        state: HtmlBrowserSessionState::Active,
        latest_frame: None,
        latest_scroll_metrics: None,
        frame_update_pending: false,
        pending_navigation: None,
        interactive: Some(interactive),
    })
}

#[test]
fn absent_prepared_frame_does_not_release_unpublished_inner_pixels() -> TestResult {
    let mut session = unpublished_session()?;
    let generation = inner_frame(&session)?.generation;
    let pixels = inner_frame(&session)?.pixels.as_ptr();
    session.publish_prepared_interactive_frame(None, None);
    assert!(session.latest_frame().is_none());
    assert_eq!(inner_frame(&session)?.generation, generation);
    assert_eq!(inner_frame(&session)?.pixels.as_ptr(), pixels);
    sync(&mut session)?;
    assert_eq!(
        session.latest_frame().map(|frame| frame.generation),
        Some(generation)
    );
    Ok(())
}

fn reject_next_frame(session: &mut HtmlBrowserSession, rejection: Rejection) -> TestResult {
    match rejection {
        Rejection::Stale => {
            let generation = inner_frame(session)?.generation;
            let current = session
                .latest_frame
                .as_mut()
                .ok_or_else(|| "accepted frame must exist".to_owned())?;
            current.generation = generation + 1;
        }
        Rejection::OriginMismatch => {
            session.source.origin = HtmlBrowserOrigin::parse("https://other.test/frame.html")
                .map_err(|error| error.to_string())?;
        }
        Rejection::Closed => session.state = HtmlBrowserSessionState::Closed,
    }
    Ok(())
}

fn assert_rejection(error: HtmlBrowserError, rejection: Rejection) {
    assert!(matches!(
        (error, rejection),
        (
            HtmlBrowserError::StaleFrameGeneration { .. },
            Rejection::Stale
        ) | (
            HtmlBrowserError::FrameOriginMismatch { .. },
            Rejection::OriginMismatch
        ) | (HtmlBrowserError::SessionClosed, Rejection::Closed)
    ));
}

fn assert_failed_transfer_preserved(
    session: &mut HtmlBrowserSession,
    rejection: Rejection,
    pointer: *const u8,
) -> TestResult {
    reject_next_frame(session, rejection)?;
    let prior = session.latest_frame().cloned();
    let metrics = session.latest_scroll_metrics().copied();
    let origin = session.source.origin.clone();
    let result = session.sync_interactive_state();
    match result {
        Err(error) => assert_rejection(error, rejection),
        Ok(()) => return Err("staged rejection must fail".to_owned()),
    }
    assert_eq!(session.latest_frame(), prior.as_ref());
    assert_eq!(session.latest_scroll_metrics(), metrics.as_ref());
    assert_eq!(session.source.origin, origin);
    assert_eq!(inner_frame(session)?.pixels.as_ptr(), pointer);
    assert!(session.take_frame_update().is_none());
    Ok(())
}

#[test]
fn rejected_resized_frame_keeps_inner_ownership_until_successful_retry() -> TestResult {
    for rejection in [
        Rejection::Stale,
        Rejection::OriginMismatch,
        Rejection::Closed,
    ] {
        retry_rejected_transfer(rejection)?;
    }
    Ok(())
}

fn stage_fragment_resize(session: &mut HtmlBrowserSession) -> TestResult {
    let interactive = session
        .interactive
        .as_mut()
        .ok_or_else(|| "interactive runtime must exist".to_owned())?;
    for input in [
        HtmlBrowserInput::PointerDown {
            x: POINTER_COORDINATE,
            y: POINTER_COORDINATE,
            button: 0,
        },
        HtmlBrowserInput::PointerUp {
            x: POINTER_COORDINATE,
            y: POINTER_COORDINATE,
            button: 0,
        },
    ] {
        interactive
            .dispatch_input(input)
            .map_err(|error| error.to_string())?;
    }
    interactive
        .resize(viewport(RESIZED_WIDTH)?)
        .map_err(|error| error.to_string())
}

#[path = "session_frame_transfer_inner_moves_tests.rs"]
mod inner_moves;
use inner_moves::{inner_frame, retry_rejected_transfer, sync, unpublished_session};
