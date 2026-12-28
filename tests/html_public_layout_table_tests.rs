use super::*;

fn whitespace_table_html(white_space: &str, cell: &str) -> String {
    format!(
        "<body style='margin:0'><table style='border-collapse:collapse;width:180px'><tr><td style='border:1px solid #246;padding:3px;white-space:{white_space}'>{cell}</td></tr></table>"
    )
}

fn assert_table_whitespace_parity(white_space: &str) -> Result<(), Box<dyn std::error::Error>> {
    let baseline = HtmlRuntime.open(
        HtmlBrowserSource::new(
            whitespace_table_html(white_space, "alpha"),
            "https://example.test/table-whitespace.html",
        )?,
        viewport()?,
    )?;
    let padded = HtmlRuntime.open(
        HtmlBrowserSource::new(
            whitespace_table_html(white_space, "\n alpha \n"),
            "https://example.test/table-whitespace.html",
        )?,
        viewport()?,
    )?;
    let baseline_frame = baseline
        .latest_frame()
        .ok_or("baseline table frame missing")?;
    let padded_frame = padded
        .latest_frame()
        .ok_or("whitespace table frame missing")?;
    assert_eq!(baseline_frame.content_height, padded_frame.content_height);
    assert!(
        baseline_frame.pixels == padded_frame.pixels,
        "table whitespace changed pixels for {white_space}"
    );
    Ok(())
}

#[test]
fn public_table_whitespace_collapses_consistently_for_normal_and_nowrap()
-> Result<(), Box<dyn std::error::Error>> {
    for white_space in ["normal", "nowrap"] {
        assert_table_whitespace_parity(white_space)?;
    }
    Ok(())
}

#[test]
fn public_block_display_break_advances_following_content_by_line_height()
-> Result<(), Box<dyn std::error::Error>> {
    const BREAK_LINE_HEIGHT: f32 = 40.0;
    let height = |content: &str| -> Result<f32, Box<dyn std::error::Error>> {
        let document = format!(
            "<body style='margin:0'><main style='line-height:{BREAK_LINE_HEIGHT}px'>{content}<div style='height:1px'></div><div style='height:200px'></div></main>"
        );
        let session = HtmlRuntime.open(
            HtmlBrowserSource::new(document, "https://example.test/block-break.html")?,
            viewport()?,
        )?;
        Ok(session
            .latest_frame()
            .ok_or("frame missing")?
            .content_height)
    };
    assert_eq!(
        height("<br style='display:block'>")?,
        height("")? + BREAK_LINE_HEIGHT
    );
    Ok(())
}

fn open_table_cell(
    cell: &str,
) -> Result<katana_render_runtime::HtmlBrowserSession, Box<dyn std::error::Error>> {
    let html = format!(
        "<body style='margin:0'><table style='border-collapse:collapse;width:180px'><tr><td style='border:1px solid #246;padding:3px'>{cell}</td></tr></table><div style='height:200px'></div>"
    );
    Ok(HtmlRuntime.open(
        HtmlBrowserSource::new(html, "https://example.test/table-cell.html")?,
        viewport()?,
    )?)
}

#[test]
fn public_table_cells_preserve_nbsp_and_br_painting() -> Result<(), Box<dyn std::error::Error>> {
    let nbsp = open_table_cell("A&nbsp;B")?;
    let plain = open_table_cell("AB")?;
    let forced_break = open_table_cell("A<br>B")?;
    let plain_mixed = open_table_cell("AB<br>C")?;
    let mixed = open_table_cell("A<span>B</span><br>C")?;
    let larger = open_table_cell("A<span style='font-size:32px'>B</span><br>C")?;
    let nbsp_frame = nbsp.latest_frame().ok_or("NBSP frame missing")?;
    let plain_frame = plain.latest_frame().ok_or("plain frame missing")?;
    let break_frame = forced_break.latest_frame().ok_or("break frame missing")?;
    let plain_mixed_frame = plain_mixed
        .latest_frame()
        .ok_or("plain mixed frame missing")?;
    let mixed_frame = mixed.latest_frame().ok_or("mixed frame missing")?;
    let larger_frame = larger.latest_frame().ok_or("larger frame missing")?;
    assert!(
        nbsp_frame.pixels != plain_frame.pixels,
        "NBSP must retain painted spacing"
    );
    assert!(break_frame.content_height > plain_frame.content_height);
    assert!(
        break_frame.pixels != plain_frame.pixels,
        "forced break must change table painting"
    );
    assert_mixed_table_geometry(plain_mixed_frame, mixed_frame, larger_frame, break_frame);
    assert!(
        mixed_frame.pixels != plain_frame.pixels,
        "mixed forced break must retain its text"
    );
    Ok(())
}

fn assert_mixed_table_geometry(
    plain: &katana_render_runtime::HtmlBrowserFrame,
    mixed: &katana_render_runtime::HtmlBrowserFrame,
    larger: &katana_render_runtime::HtmlBrowserFrame,
    forced_break: &katana_render_runtime::HtmlBrowserFrame,
) {
    assert_eq!(plain.content_height, forced_break.content_height);
    assert_eq!(mixed.content_height, plain.content_height);
    assert!(full_frame_similarity(&mixed.pixels, &plain.pixels) >= 0.99);
    assert!(larger.content_height > plain.content_height);
}

#[test]
fn public_table_cells_neutral_nested_inline_preserves_line_geometry()
-> Result<(), Box<dyn std::error::Error>> {
    let plain = open_table_cell("AB<br>C")?;
    let nested = open_table_cell("A<span><span>B</span></span><br>C")?;
    let plain_frame = plain.latest_frame().ok_or("plain frame missing")?;
    let nested_frame = nested.latest_frame().ok_or("nested frame missing")?;
    let larger = open_table_cell("A<span><span style='font-size:32px'>B</span></span><br>C")?;
    let larger_frame = larger.latest_frame().ok_or("nested larger frame missing")?;
    assert!(larger_frame.content_height > plain_frame.content_height);
    assert_eq!(nested_frame.content_height, plain_frame.content_height);
    assert!(
        full_frame_similarity(&nested_frame.pixels, &plain_frame.pixels) >= 0.99,
        "neutral nested inline full-frame score below 99"
    );
    Ok(())
}

#[test]
fn public_neutral_inline_keeps_its_declared_text_color() -> Result<(), Box<dyn std::error::Error>> {
    let session = open_table_cell("A<span style='color:#ff0000'>B</span><br>C")?;
    let frame = session
        .latest_frame()
        .ok_or("colored inline frame missing")?;
    /* WHY: ChromeのLCD描画でも、細い文字には純色の画素が生じない場合がある。 */
    assert!(frame.pixels.as_chunks::<4>().0.iter().any(|pixel| {
        let [red, green, blue, _] = *pixel;
        red.saturating_sub(green.max(blue)) >= 32
    }));
    Ok(())
}
