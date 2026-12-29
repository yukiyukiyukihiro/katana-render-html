use super::*;

pub(super) fn diagnostic_selection() -> TestResult<DiagnosticSelection> {
    Ok(DiagnosticSelection {
        text: diagnostic_selected_text()?,
        id: diagnostic_selected_svg_text_id()?,
        family: diagnostic_selected_svg_font_family()?,
    })
}

fn diagnostic_selected_text() -> TestResult<Option<String>> {
    let text = match std::env::var("KRR_HTML_LAYOUT_DIAGNOSTIC_TEXT") {
        Ok(value) => value,
        Err(std::env::VarError::NotPresent) => return Ok(None),
        Err(error) => return Err(to_string(error)),
    };
    if text.is_empty() || text.len() > 256 || !text.chars().any(is_cjk) {
        return Err("diagnostic text must be a nonempty CJK string up to 256 bytes".into());
    }
    Ok(Some(text))
}

fn diagnostic_selected_svg_text_id() -> TestResult<Option<String>> {
    let id = match std::env::var("KRR_HTML_LAYOUT_DIAGNOSTIC_SVG_TEXT_ID") {
        Ok(value) => value,
        Err(std::env::VarError::NotPresent) => return Ok(None),
        Err(error) => return Err(to_string(error)),
    };
    if id.is_empty() || id.len() > 128 || !id.starts_with("krr-html-text-") {
        return Err(
            "diagnostic SVG text id must be a krr-html-text identifier up to 128 bytes".into(),
        );
    }
    Ok(Some(id))
}

fn diagnostic_selected_svg_font_family() -> TestResult<Option<String>> {
    let family = match std::env::var("KRR_HTML_LAYOUT_DIAGNOSTIC_SVG_FONT_FAMILY") {
        Ok(value) => value,
        Err(std::env::VarError::NotPresent) => return Ok(None),
        Err(error) => return Err(to_string(error)),
    };
    if family.is_empty() || family.len() > 128 {
        return Err("diagnostic SVG font family must be nonempty and up to 128 bytes".into());
    }
    Ok(Some(family))
}

fn is_cjk(character: char) -> bool {
    matches!(character, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}')
}

pub(super) fn diagnostic_source() -> TestResult<HtmlBrowserSource> {
    let path = std::env::var_os("KRR_HTML_LAYOUT_DIAGNOSTIC_INPUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/html/library-reservation-fidelity.html")
        })
        .canonicalize()
        .map_err(to_string)?;
    let html = fs::read_to_string(&path).map_err(to_string)?;
    let origin =
        url::Url::from_file_path(path).map_err(|()| "invalid diagnostic origin".to_string())?;
    HtmlBrowserSource::new(html, origin.as_str()).map_err(to_string)
}

pub(super) fn diagnostic_dimension(name: &str, default: u32) -> TestResult<u32> {
    match std::env::var(name) {
        Ok(width) => width.parse().map_err(to_string),
        Err(std::env::VarError::NotPresent) => Ok(default),
        Err(error) => Err(to_string(error)),
    }
}

pub(super) fn apply_diagnostic_scroll(session: &mut HtmlInteractiveSession) -> TestResult {
    let raw = match std::env::var("KRR_HTML_LAYOUT_DIAGNOSTIC_SCROLL") {
        Ok(raw) => raw,
        Err(std::env::VarError::NotPresent) => return Ok(()),
        Err(error) => return Err(to_string(error)),
    };
    let scroll: f32 = raw.parse().map_err(to_string)?;
    if !scroll.is_finite() || scroll < 0.0 {
        return Err("diagnostic scroll must be finite and nonnegative".into());
    }
    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: 0.0,
            delta_y: scroll,
        })
        .map_err(to_string)?;
    Ok(())
}

pub(super) fn write_diagnostic_files(
    output: &std::ffi::OsStr,
    report: &serde_json::Value,
    frame: Option<&crate::renderer::backends::html_browser::HtmlBrowserFrame>,
) -> TestResult {
    fs::write(
        output,
        serde_json::to_vec_pretty(&report).map_err(to_string)?,
    )
    .map_err(to_string)?;
    if let Some(frame) = frame {
        let png = format!("{}.png", output.to_string_lossy());
        image::save_buffer_with_format(
            png,
            &frame.pixels,
            frame.viewport.width,
            frame.viewport.height,
            image::ColorType::Rgba8,
            image::ImageFormat::Png,
        )
        .map_err(to_string)?;
    }
    Ok(())
}

pub(super) fn create_diagnostic_directory(output: &std::ffi::OsStr) -> TestResult {
    if let Some(parent) = std::path::Path::new(output).parent() {
        fs::create_dir_all(parent).map_err(to_string)?;
    }
    Ok(())
}
