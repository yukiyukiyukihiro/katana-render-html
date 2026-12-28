use super::*;

#[test]
fn native_select_matches_chrome_text_inset_frame_and_chevron_pixels() -> Result<(), String> {
    /* 黒8点はChromeと厳密一致させ、周辺AAは異なるrasterizerの計測済み誤差を上限にする。 */
    let mut session = fixed_width_session(DEVICE_SCALE)?;
    let layout = session.layout().map_err(test_error)?;
    let native = box_for(&mut session, "native")?;
    assert_eq!(
        (native.width, native.height),
        (CHEVRON_FIXTURE_WIDTH, SELECT_HEIGHT)
    );
    assert_eq!(first_text_x(&layout.svg), Some(UA_TEXT_X));
    assert!(layout.svg.contains(r#"M 47 7 l 4 4 l 4 -4"#));
    assert_frame_and_chevron_pixels(&session, native.x, native.y)
}

#[test]
fn native_select_chevron_preserves_logical_geometry_at_double_device_scale() -> Result<(), String> {
    let mut session = fixed_width_session(DOUBLE_DEVICE_SCALE)?;
    let layout = session.layout().map_err(test_error)?;
    let native = box_for(&mut session, "native")?;
    let frame = session
        .latest_frame()
        .ok_or("missing high-DPI select frame")?;
    assert_eq!(
        (native.width, native.height),
        (CHEVRON_FIXTURE_WIDTH, SELECT_HEIGHT)
    );
    assert!(layout.svg.contains(r#"M 47 7 l 4 4 l 4 -4"#));
    assert_eq!(frame.viewport.device_scale_factor, DOUBLE_DEVICE_SCALE);
    assert_eq!(frame.viewport.width, DOUBLE_VIEWPORT_WIDTH);
    assert_eq!(frame.viewport.height, DOUBLE_VIEWPORT_HEIGHT);
    Ok(())
}

fn fixed_width_session(device_scale: f32) -> Result<super::super::HtmlInteractiveSession, String> {
    /* WHY: 字幅から独立して、Chromeの参照画像と同じ幅で矢印のピクセルを比較する。 */
    let html = format!(
        "<style>#native{{width:{CHEVRON_FIXTURE_WIDTH}px;box-sizing:border-box}}</style>{HTML}"
    );
    session_at_device_scale(&html, device_scale)
}

fn assert_frame_and_chevron_pixels(
    session: &super::super::HtmlInteractiveSession,
    x: f32,
    y: f32,
) -> Result<(), String> {
    assert_pixels(
        session,
        x,
        y,
        &[
            (UA_FILL_OFFSET.0, UA_FILL_OFFSET.1, UA_FILL),
            (UA_BORDER_OFFSET.0, UA_BORDER_OFFSET.1, UA_BORDER),
        ],
    )?;
    assert_chevron_black_pixels(session, x, y)?;
    let error = chevron_gray_error(session, x, y)?;
    assert!(
        error <= MAX_CHEVRON_GRAY_ERROR,
        "chevron grayscale error {error} exceeds measured rasterizer bound {MAX_CHEVRON_GRAY_ERROR}"
    );
    Ok(())
}

fn assert_chevron_black_pixels(
    session: &super::super::HtmlInteractiveSession,
    x: f32,
    y: f32,
) -> Result<(), String> {
    let pixels = UA_CHEVRON_BLACK_OFFSETS.map(|(offset_x, offset_y)| {
        (
            offset_x,
            offset_y,
            [BLACK_CHANNEL, BLACK_CHANNEL, BLACK_CHANNEL, OPAQUE_CHANNEL],
        )
    });
    assert_pixels(session, x, y, &pixels)
}

fn chevron_gray_error(
    session: &super::super::HtmlInteractiveSession,
    x: f32,
    y: f32,
) -> Result<u32, String> {
    let frame = session.latest_frame().ok_or("missing select frame")?;
    let mut error = 0;
    for (row, samples) in UA_CHEVRON_GRAYSCALE_ROWS.iter().enumerate() {
        for (column, expected) in samples.iter().enumerate() {
            let actual = frame_pixel(frame, x, y, row, column)?;
            assert_eq!(actual[3], OPAQUE_CHANNEL, "chevron alpha ({column}, {row})");
            assert_eq!(actual[0], actual[1], "chevron red/green ({column}, {row})");
            assert_eq!(actual[1], actual[2], "chevron green/blue ({column}, {row})");
            error += u32::from(actual[0].abs_diff(*expected));
        }
    }
    Ok(error)
}

fn frame_pixel(
    frame: &super::super::super::super::html_browser::HtmlBrowserFrame,
    x: f32,
    y: f32,
    row: usize,
    column: usize,
) -> Result<[u8; RGBA_CHANNELS], String> {
    let pixel_x = x as usize + UA_CHEVRON_ORIGIN.0 as usize + column;
    let pixel_y = y as usize + UA_CHEVRON_ORIGIN.1 as usize + row;
    let start = (pixel_y * frame.viewport.width as usize + pixel_x) * RGBA_CHANNELS;
    frame
        .pixels
        .get(start..start + RGBA_CHANNELS)
        .and_then(|pixel| pixel.try_into().ok())
        .ok_or(format!("missing chevron pixel ({pixel_x}, {pixel_y})"))
}
