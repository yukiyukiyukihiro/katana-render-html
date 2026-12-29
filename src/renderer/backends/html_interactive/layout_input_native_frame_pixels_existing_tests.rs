use super::*;

#[test]
fn native_input_frame_keeps_chrome_core_pixels_after_resize_and_scroll() -> Result<(), String> {
    let mut session = start()?;
    assert_native_pixels(&mut session, "native-top")?;
    assert_native_pixels(&mut session, "native-data")?;
    assert_native_pixels(&mut session, "invalid")?;
    assert_control_box_matches_target(&mut session, "checkbox")?;
    assert_disabled_input_keeps_existing_frame(&mut session)?;
    assert_radius_input_keeps_existing_frame(&mut session)?;
    let layout = session.layout().map_err(test_error)?;
    assert!(layout.svg.contains(r#"rx="1.5" ry="1.5""#));

    let resized =
        HtmlBrowserViewport::new(RESIZED_VIEWPORT_WIDTH, VIEWPORT_HEIGHT, DEVICE_SCALE_FACTOR)
            .map_err(test_error)?;
    session.resize(resized).map_err(test_error)?;
    assert_native_pixels(&mut session, "native-top")?;

    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: 0.0,
            delta_y: SCROLL_TO_LAST_INPUT,
        })
        .map_err(test_error)?;
    let frame = session
        .latest_frame()
        .ok_or("missing scrolled input frame")?;
    assert!(frame.scroll_y > 0.0, "native input scroll was not applied");
    assert_native_pixels(&mut session, "native-scroll")
}

pub(super) fn assert_native_pixels(
    session: &mut HtmlInteractiveSession,
    id: &str,
) -> Result<(), String> {
    let input = box_for(session, id)?;
    assert_box_matches_target(session, id, &input)?;
    let diagnostic = native_frame_diagnostic(session, &input);
    let frame = session.latest_frame().ok_or("missing native input frame")?;
    let x = input.x as usize;
    let y = visible_sample_y(frame, &input, id)?;
    assert_eq!(
        pixel(frame, x, y).map_err(|error| format!(
            "{error}; {diagnostic}; {}",
            frame_visibility_diagnostic(frame, &input, y)
        ))?,
        NATIVE_BORDER,
        "{id} input border; {diagnostic}"
    );
    assert_eq!(
        pixel(frame, x + INNER_FRAME_X_OFFSET, y).map_err(|error| format!(
            "{error}; {diagnostic}; {}",
            frame_visibility_diagnostic(frame, &input, y)
        ))?,
        NATIVE_FILL,
        "{id} input fill; {diagnostic}"
    );
    assert_native_frame_geometry(session, &diagnostic)?;
    Ok(())
}

fn assert_disabled_input_keeps_existing_frame(
    session: &mut HtmlInteractiveSession,
) -> Result<(), String> {
    let input = box_for(session, "disabled")?;
    let frame = session
        .latest_frame()
        .ok_or("missing disabled input frame")?;
    let x = input.x as usize;
    let y = visible_sample_y(frame, &input, "disabled")?;
    assert_eq!(
        pixel(frame, x, y)?,
        NATIVE_BORDER,
        "disabled input outer border"
    );
    assert_eq!(
        pixel(frame, x + INNER_FRAME_X_OFFSET, y)?,
        NATIVE_BORDER,
        "disabled input inner border"
    );
    Ok(())
}

fn assert_radius_input_keeps_existing_frame(
    session: &mut HtmlInteractiveSession,
) -> Result<(), String> {
    let input = box_for(session, "radius")?;
    let frame = session.latest_frame().ok_or("missing radius input frame")?;
    let x = input.x as usize;
    let y = visible_sample_y(frame, &input, "radius")?;
    assert_eq!(
        pixel(frame, x, y)?,
        NATIVE_BORDER,
        "radius input outer border"
    );
    assert_eq!(
        pixel(frame, x + INNER_FRAME_X_OFFSET, y)?,
        NATIVE_BORDER,
        "radius input inner border"
    );
    Ok(())
}

fn assert_control_box_matches_target(
    session: &mut HtmlInteractiveSession,
    id: &str,
) -> Result<(), String> {
    let input = box_for(session, id)?;
    assert_box_matches_target(session, id, &input)
}

pub(super) fn assert_box_matches_target(
    session: &mut HtmlInteractiveSession,
    id: &str,
    input: &ElementBox,
) -> Result<(), String> {
    let node_id = session.runtime.node_for_element_id(id).ok_or(id)?.0;
    let target = session
        .hit_targets
        .iter()
        .find(|target| target.node_id == node_id)
        .ok_or(format!("missing input target: {id}"))?;
    assert_eq!(
        (input.x, input.y, input.width, input.height),
        (target.x, target.y, target.width, target.height),
        "{id} element box and hit target diverged"
    );
    Ok(())
}

pub(super) fn pixel(
    frame: &crate::renderer::backends::html_browser::HtmlBrowserFrame,
    x: usize,
    y: usize,
) -> Result<[u8; RGBA_CHANNELS], String> {
    let start = (y * frame.viewport.width as usize + x) * RGBA_CHANNELS;
    frame
        .pixels
        .get(start..start + RGBA_CHANNELS)
        .and_then(|value| value.try_into().ok())
        .ok_or(format!("missing input pixel ({x}, {y})"))
}
