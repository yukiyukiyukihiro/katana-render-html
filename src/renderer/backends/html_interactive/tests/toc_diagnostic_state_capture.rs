use super::*;

pub(super) fn capture_entry(
    source: &HtmlBrowserSource,
    context: CaptureContext<'_>,
) -> TestResult<Value> {
    let mut session =
        HtmlInteractiveSession::start(source.clone(), context.viewport).map_err(to_string)?;
    let (pointer_x, pointer_y, pointer_trace) = click_entry(&mut session, context.entry)?;
    assert_fragment(&session, &context.entry.hash)?;
    let prepared = prepare_capture(&mut session, context.entry, context.height)?;
    let mut capture = write_capture(&prepared.frame, &prepared.layout.svg, &context)?;
    capture["pointer"] = json!({ "x": pointer_x, "y": pointer_y });
    capture["pointerTrace"] = json!(pointer_trace);
    capture["targetTop"] = json!(prepared.target.1 - prepared.frame.scroll_y);
    capture["targetHeight"] = json!(prepared.target.3);
    Ok(capture)
}

pub(super) fn prepare_capture(
    session: &mut HtmlInteractiveSession,
    entry: &TocEntry,
    height: u32,
) -> TestResult<PreparedCapture> {
    let target = target_geometry(session, entry)?;
    let frame = session
        .latest_frame()
        .ok_or_else(|| "missing post-click frame".to_string())?
        .clone();
    if target.1 + target.3 <= frame.scroll_y || target.1 >= frame.scroll_y + height as f32 {
        return Err(format!(
            "#{} target is outside viewport after click",
            entry.hash
        ));
    }
    let frame_state = frame_state(&frame, session, target)?;
    let layout = session.layout().map_err(to_string)?;
    assert_same_state(session, &layout, &frame_state, entry)?;
    Ok(PreparedCapture {
        frame,
        layout,
        target,
    })
}

fn frame_state(
    frame: &HtmlBrowserFrame,
    session: &HtmlInteractiveSession,
    target: (f32, f32, f32, f32),
) -> TestResult<FrameState> {
    Ok(FrameState {
        scroll_y: frame.scroll_y,
        content_height: frame.content_height,
        generation: frame.generation,
        viewport: frame.viewport,
        fragment: current_fragment(session)?,
        target,
    })
}

fn target_geometry(
    session: &HtmlInteractiveSession,
    entry: &TocEntry,
) -> TestResult<(f32, f32, f32, f32)> {
    session
        .element_boxes
        .iter()
        .find(|box_| box_.node_id == entry.target_node_id)
        .map(|box_| (box_.x, box_.y, box_.width, box_.height))
        .ok_or_else(|| format!("missing target box for #{}", entry.hash))
}

fn layout_target_geometry(
    layout: &LayoutResult,
    entry: &TocEntry,
) -> TestResult<(f32, f32, f32, f32)> {
    layout
        .element_boxes
        .iter()
        .find(|box_| box_.node_id == entry.target_node_id)
        .map(|box_| (box_.x, box_.y, box_.width, box_.height))
        .ok_or_else(|| format!("missing SVG target box for #{}", entry.hash))
}

fn assert_same_state(
    session: &HtmlInteractiveSession,
    layout: &LayoutResult,
    state: &FrameState,
    entry: &TocEntry,
) -> TestResult {
    assert_frame_state(session, state)?;
    assert_session_layout_state(session, layout, state);
    assert_eq!(current_fragment(session)?, state.fragment);
    assert_eq!(layout_target_geometry(layout, entry)?, state.target);
    Ok(())
}

fn assert_frame_state(session: &HtmlInteractiveSession, state: &FrameState) -> TestResult {
    let refreshed_frame = session
        .latest_frame()
        .ok_or_else(|| "frame disappeared while writing SVG".to_string())?;
    assert!((refreshed_frame.scroll_y - state.scroll_y).abs() < 0.01);
    assert!((refreshed_frame.content_height - state.content_height).abs() < 0.01);
    assert_eq!(refreshed_frame.viewport, state.viewport);
    assert_eq!(refreshed_frame.generation, state.generation);
    Ok(())
}

fn assert_session_layout_state(
    session: &HtmlInteractiveSession,
    layout: &LayoutResult,
    state: &FrameState,
) {
    assert!((session.scroll_geometry.scroll_y - state.scroll_y).abs() < 0.01);
    assert!((session.scroll_geometry.content_height - state.content_height).abs() < 0.01);
    assert!((layout.content_height - state.content_height).abs() < 0.01);
    assert_eq!(session.viewport, state.viewport);
}

pub(super) fn assert_fragment(session: &HtmlInteractiveSession, expected: &str) -> TestResult {
    let actual = current_fragment(session)?;
    (actual == expected)
        .then_some(())
        .ok_or_else(|| format!("expected #{expected}, got #{actual}"))
}

fn current_fragment(session: &HtmlInteractiveSession) -> TestResult<String> {
    session
        .source
        .origin
        .as_str()
        .split('#')
        .nth(1)
        .map(ToOwned::to_owned)
        .ok_or_else(|| "post-click source fragment is missing".to_string())
}
