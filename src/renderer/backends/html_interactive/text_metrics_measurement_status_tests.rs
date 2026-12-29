use super::*;

#[test]
fn text_measurement_handles_empty_cached_and_bounded_paths() {
    let style = CssStyle::browser_default();
    assert_eq!(text_width("", &style), 0.0);
    let first = text_width("cached", &style);
    assert_eq!(text_width("cached", &style), first);

    for index in 0..8 {
        assert!(text_width(&format!("entry-{index}"), &style) > 0.0);
    }
    TEXT_WIDTH_CACHE.with(|cache| {
        assert!(cache.borrow().len() <= MAX_CACHED_MEASUREMENTS);
    });
}

#[test]
fn measurement_status_matches_legacy_width() -> Result<(), String> {
    let style = CssStyle::browser_default();
    let legacy = SvgRasterizeOps::measure_html_text(
        "status probe",
        style.used_font_family(),
        style.font_size,
        style.font_weight,
        style.italic,
        style.letter_spacing,
        style.font_feature_settings.as_deref(),
    );
    let status = SvgRasterizeOps::measure_html_text_with_cache_status(
        "status probe",
        style.used_font_family(),
        style.font_size,
        style.font_weight,
        style.italic,
        style.letter_spacing,
        style.font_feature_settings.as_deref(),
    );
    let expected = legacy.map_err(legacy_measurement_error)?;
    let (actual, shaped) = status.map_err(status_measurement_error)?;
    assert!(shaped);
    assert_eq!(expected, actual);

    Ok(())
}

#[test]
fn measurement_status_marks_empty_and_fallback() -> Result<(), String> {
    let style = CssStyle::browser_default();
    let empty = SvgRasterizeOps::measure_html_text_with_cache_status(
        "",
        style.used_font_family(),
        style.font_size,
        style.font_weight,
        style.italic,
        style.letter_spacing,
        style.font_feature_settings.as_deref(),
    );
    assert!(matches!(empty, Ok((0.0, false))));

    let fallback = SvgRasterizeOps::measure_html_text_with_cache_status(
        "fallback",
        "Definitely Missing Font",
        style.font_size,
        style.font_weight,
        style.italic,
        style.letter_spacing,
        style.font_feature_settings.as_deref(),
    );
    let (_, shaped) = fallback.map_err(fallback_measurement_error)?;
    assert!(!shaped);
    Ok(())
}

fn legacy_measurement_error(error: crate::markdown::svg_rasterize::SvgRasterizeError) -> String {
    format!("legacy measurement failed: {error}")
}

pub(super) fn status_measurement_error(
    error: crate::markdown::svg_rasterize::SvgRasterizeError,
) -> String {
    format!("status measurement failed: {error}")
}

fn fallback_measurement_error(error: crate::markdown::svg_rasterize::SvgRasterizeError) -> String {
    format!("fallback measurement failed: {error}")
}

#[test]
fn measurement_errors_preserve_real_svg_parse_failure() -> Result<(), String> {
    let error = SvgRasterizeOps::rasterize_svg("<", 1.0)
        .err()
        .ok_or("SVG parse failure missing")?;
    let expected = error.to_string();
    assert_eq!(
        legacy_measurement_error(error),
        format!("legacy measurement failed: {expected}")
    );
    let status_error = SvgRasterizeOps::rasterize_svg("<", 1.0)
        .err()
        .ok_or("SVG parse failure missing")?;
    assert_eq!(
        status_measurement_error(status_error),
        format!("status measurement failed: {expected}")
    );
    let fallback_error = SvgRasterizeOps::rasterize_svg("<", 1.0)
        .err()
        .ok_or("SVG parse failure missing")?;
    assert_eq!(
        fallback_measurement_error(fallback_error),
        format!("fallback measurement failed: {expected}")
    );
    Ok(())
}
