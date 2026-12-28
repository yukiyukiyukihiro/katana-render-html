use super::*;

pub(super) fn prepare_capture(
    request: &CaptureRequest<'_>,
    session: &mut HtmlInteractiveSession,
) -> TestResult<PreparedCapture> {
    let viewport =
        HtmlBrowserViewport::new(request.spec.width, request.spec.height, request.spec.scale)
            .map_err(to_string)?;
    let source_before = sha256_file(&request.context.source_path)?;
    let binary_before = sha256_file(&std::env::current_exe().map_err(to_string)?)?;
    if source_before != request.context.html_sha || binary_before != request.context.binary_sha {
        return Err("pre-capture provenance mismatch".into());
    }
    scroll_to_request(session, request.scroll)?;
    let frame = session
        .latest_frame()
        .ok_or("missing latest frame")?
        .clone();
    if (frame.scroll_y - request.scroll.actual).abs() >= 0.01 || frame.viewport != viewport {
        return Err("frame state mismatch".into());
    }
    let (layout, snapshot) = capture_layout(session, &frame)?;
    Ok(PreparedCapture {
        frame,
        layout,
        snapshot,
        source_before,
        binary_before,
    })
}

fn capture_layout(
    session: &mut HtmlInteractiveSession,
    frame: &HtmlBrowserFrame,
) -> TestResult<(LayoutResult, Snapshot)> {
    let snapshot = Snapshot {
        generation: frame.generation,
        scroll_y: frame.scroll_y,
        content_height: frame.content_height,
        viewport: frame.viewport,
    };
    let layout = session.layout().map_err(to_string)?;
    assert_state(session, &layout, &snapshot)?;
    Ok((layout, snapshot))
}

fn scroll_to_request(session: &mut HtmlInteractiveSession, scroll: &Scroll) -> TestResult {
    let previous = session
        .latest_frame()
        .ok_or("missing pre-scroll frame")?
        .scroll_y;
    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: 0.0,
            delta_y: scroll.requested - previous,
        })
        .map_err(to_string)
}

fn assert_state(
    session: &HtmlInteractiveSession,
    layout: &crate::renderer::backends::html_interactive::types::LayoutResult,
    state: &Snapshot,
) -> TestResult {
    let frame = session
        .latest_frame()
        .ok_or("frame disappeared after SVG")?;
    if (frame.scroll_y - state.scroll_y).abs() >= 0.01
        || (frame.content_height - state.content_height).abs() >= 0.01
        || frame.generation != state.generation
        || frame.viewport != state.viewport
        || (layout.content_height - state.content_height).abs() >= 0.01
    {
        return Err("post-SVG state mismatch".into());
    }
    Ok(())
}

#[test]
fn full_scroll_guard_rejects_stale_real_session_snapshots() -> TestResult {
    let source = HtmlBrowserSource::new(
        "<div style='height:500px'>state guard</div>",
        "https://example.test/guard.html",
    )
    .map_err(to_string)?;
    let viewport = HtmlBrowserViewport::new(120, 80, 1.0).map_err(to_string)?;
    let mut session = HtmlInteractiveSession::start(source, viewport).map_err(to_string)?;
    let frame = session.latest_frame().ok_or("missing real frame")?.clone();
    let (layout, snapshot) = capture_layout(&mut session, &frame)?;
    assert!(assert_state(&session, &layout, &snapshot).is_ok());
    assert_stale_snapshots_rejected(&session, &layout, snapshot)
}

fn assert_stale_snapshots_rejected(
    session: &HtmlInteractiveSession,
    layout: &LayoutResult,
    snapshot: Snapshot,
) -> TestResult {
    for field in 0..4 {
        let mut stale = snapshot;
        match field {
            0 => stale.generation += 1,
            1 => stale.scroll_y += 1.0,
            2 => stale.content_height += 1.0,
            _ => stale.viewport = HtmlBrowserViewport::new(121, 80, 1.0).map_err(to_string)?,
        }
        assert!(assert_state(session, layout, &stale).is_err());
    }
    Ok(())
}

#[test]
fn sequential_public_scroll_reaches_absolute_manifest_requests() -> TestResult {
    let source = HtmlBrowserSource::new(
        "<div style='height:500px'>scroll</div>",
        "https://example.test/scroll.html",
    )
    .map_err(to_string)?;
    let viewport = HtmlBrowserViewport::new(120, 80, 1.0).map_err(to_string)?;
    let mut session = HtmlInteractiveSession::start(source, viewport).map_err(to_string)?;
    for requested in [160.0, 40.0, 0.0] {
        scroll_to_request(
            &mut session,
            &Scroll {
                requested,
                actual: requested,
            },
        )?;
        assert_eq!(
            session
                .latest_frame()
                .ok_or("missing scrolled frame")?
                .scroll_y,
            requested
        );
    }
    Ok(())
}
