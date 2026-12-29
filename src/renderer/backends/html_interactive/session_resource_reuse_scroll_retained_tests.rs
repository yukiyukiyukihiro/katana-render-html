use super::*;

pub(super) fn source(root: &Path) -> TestResult<HtmlBrowserSource> {
    let path = root.join("index.html");
    std::fs::write(&path, HTML)?;
    let origin = url::Url::from_file_path(path).map_err(|()| "invalid fixture origin")?;
    Ok(HtmlBrowserSource::new(HTML, origin.as_str())?)
}

pub(super) fn audit(scope: ResourceAuditScope, root: &Path, name: &str) -> TestResult<Inventory> {
    scope.finish(&root.join(name)).map_err(Into::into)
}

fn assert_color(frame: &HtmlBrowserFrame, color: [u8; RGBA_CHANNELS], present: bool) {
    assert_eq!(
        frame.pixels.as_chunks::<RGBA_CHANNELS>().0.contains(&color),
        present
    );
}

fn assert_frame_and_state(
    session: &mut HtmlInteractiveSession,
    viewport: HtmlBrowserViewport,
) -> TestResult {
    let frame = session.latest_frame().ok_or("missing frame")?;
    assert_eq!(frame.viewport, viewport);
    assert_eq!(
        frame.pixels.len(),
        viewport.width as usize * viewport.height as usize * RGBA_CHANNELS
    );
    assert_color(frame, GREEN, true);
    assert_color(frame, RED, true);
    assert_color(frame, BLUE, false);
    let state = session
        .runtime
        .snapshot()
        .map_err(|error| error.to_string())?;
    assert!(state.contains("retained"));
    let sentinel = session
        .runtime
        .observe_feature_state("window.resourceSentinel")?;
    assert_eq!(sentinel, RETAINED_SENTINEL);
    Ok(())
}

fn scroll_retained_session(
    session: &mut HtmlInteractiveSession,
    viewport: HtmlBrowserViewport,
) -> TestResult {
    session.dispatch_input(
        crate::renderer::backends::html_browser::HtmlBrowserInput::Scroll {
            delta_x: 0.0,
            delta_y: SMALL_SCROLL_DELTA,
        },
    )?;
    assert_frame_and_state(session, viewport)?;
    assert_eq!(
        session
            .latest_frame()
            .ok_or("missing scrolled frame")?
            .scroll_y,
        SMALL_SCROLL_DELTA
    );
    Ok(())
}

fn assert_fresh_session(
    root: &Path,
    source: HtmlBrowserSource,
    resized: HtmlBrowserViewport,
) -> TestResult {
    let fresh_audit = ResourceAuditScope::start();
    let fresh = HtmlInteractiveSession::start(source, resized)?;
    let fresh_inventory = audit(fresh_audit, root, "fresh-audit")?;
    assert!(!fresh_inventory.complete);
    assert!(fresh_inventory.reason.contains("image.png"));
    assert!(
        fresh_inventory
            .requests
            .as_array()
            .ok_or("missing requests")?
            .iter()
            .any(|row| row["url"]
                .as_str()
                .is_some_and(|url| url.ends_with("style.css")))
    );
    let frame = fresh.latest_frame().ok_or("missing fresh frame")?;
    assert_eq!(frame.viewport, resized);
    assert_color(frame, BLUE, true);
    assert_color(frame, GREEN, false);
    assert_color(frame, RED, false);
    Ok(())
}

#[test]
fn resize_reuses_loaded_resources_and_fresh_session_observes_changes() -> TestResult {
    let fixture = tempfile::tempdir()?;
    let root = fixture.path();
    css(root, "#00a000")?;
    RgbaImage::from_pixel(16, 16, Rgba(RED)).save(root.join("image.png"))?;
    let source = source(root)?;
    let initial = HtmlBrowserViewport::new(100, 80, 1.0)?;
    let resized = HtmlBrowserViewport::new(120, 80, 1.0)?;

    let initial_audit = ResourceAuditScope::start();
    let mut session = HtmlInteractiveSession::start(source.clone(), initial)?;
    assert_initial_inventory(audit(initial_audit, root, "initial-audit")?, root)?;
    retain_runtime_state(&mut session)?;
    assert_frame_and_state(&mut session, initial)?;

    css(root, "#0000ff")?;
    std::fs::remove_file(root.join("image.png"))?;
    assert_retained_resources_after_resize_and_scroll(&mut session, root, initial, resized)?;
    assert_fresh_session(root, source, resized)
}

fn assert_retained_resources_after_resize_and_scroll(
    session: &mut HtmlInteractiveSession,
    root: &Path,
    initial: HtmlBrowserViewport,
    resized: HtmlBrowserViewport,
) -> TestResult {
    let retained_audit = ResourceAuditScope::start();
    session.resize(initial)?;
    assert_frame_and_state(session, initial)?;
    session.resize(resized)?;
    assert_frame_and_state(session, resized)?;
    scroll_retained_session(session, resized)?;
    let retained_inventory = audit(retained_audit, root, "resize-scroll-audit")?;
    assert!(retained_inventory.complete, "{}", retained_inventory.reason);
    assert_eq!(
        retained_inventory.requests.as_array().map(Vec::len),
        Some(0)
    );
    Ok(())
}
