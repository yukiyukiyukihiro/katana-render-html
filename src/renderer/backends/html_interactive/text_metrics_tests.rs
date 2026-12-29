use super::{
    MAX_CACHED_MEASUREMENTS, TEXT_WIDTH_CACHE, TextMeasurementCacheScope, TextMeasurementKey,
    heuristic_text_width, insert_bounded_measurement, text_width,
};
use crate::markdown::svg_rasterize::SvgRasterizeOps;
use crate::renderer::backends::html_interactive::style::CssStyle;
use std::collections::HashMap;

fn measured_text_width(text: &str, style: &CssStyle) -> f32 {
    match SvgRasterizeOps::measure_html_text_with_cache_status(
        text,
        style.used_font_family(),
        style.font_size,
        style.font_weight,
        style.italic,
        style.letter_spacing,
        style.font_feature_settings.as_deref(),
    ) {
        Ok((width, _)) => width,
        Err(_) => heuristic_text_width(text, style),
    }
}

#[test]
fn measurement_key_separates_languages_with_the_same_author_family() {
    let style_for_language = |language: &str| {
        CssStyle::from_element(
            "p",
            &[
                ("lang".into(), language.into()),
                ("style".into(), "font-family: Arial".into()),
            ],
            &CssStyle::browser_default(),
        )
    };
    let japanese = style_for_language("ja");
    let chinese = style_for_language("zh-Hans");
    assert_eq!(japanese.used_font_family(), chinese.used_font_family());
    assert_ne!(
        TextMeasurementKey::new("装", &japanese),
        TextMeasurementKey::new("装", &chinese),
    );
}

#[cfg(target_os = "linux")]
#[test]
fn linux_measured_text_width_uses_the_shaped_measurement() -> Result<(), String> {
    let style = CssStyle::browser_default();
    let direct = SvgRasterizeOps::measure_html_text_with_cache_status(
        "Linux text measurement",
        style.used_font_family(),
        style.font_size,
        style.font_weight,
        style.italic,
        style.letter_spacing,
        style.font_feature_settings.as_deref(),
    )
    .map_err(measurement_status::status_measurement_error)?;
    assert!(direct.1);
    assert_eq!(
        measured_text_width("Linux text measurement", &style),
        direct.0
    );
    Ok(())
}

#[test]
fn render_scope_discards_previous_widths_and_releases_cache_storage() {
    let style = CssStyle::browser_default();
    assert!(text_width("previous document", &style) > 0.0);
    {
        let _scope = TextMeasurementCacheScope::enter();
        TEXT_WIDTH_CACHE.with(|cache| assert!(cache.borrow().is_empty()));
        assert!(text_width("current document", &style) > 0.0);
        TEXT_WIDTH_CACHE.with(|cache| assert!(!cache.borrow().is_empty()));
    }
    TEXT_WIDTH_CACHE.with(|cache| {
        assert!(cache.borrow().is_empty());
        assert_eq!(cache.borrow().capacity(), 0);
    });
}

#[test]
fn bounded_cache_eviction_preserves_capacity_instead_of_clearing() {
    let style = CssStyle::browser_default();
    let mut cache = HashMap::new();
    insert_bounded_measurement(&mut cache, TextMeasurementKey::new("first", &style), 1.0, 2);
    insert_bounded_measurement(
        &mut cache,
        TextMeasurementKey::new("second", &style),
        2.0,
        2,
    );
    insert_bounded_measurement(&mut cache, TextMeasurementKey::new("third", &style), 3.0, 2);

    assert_eq!(cache.len(), 2);
}

#[cfg(target_os = "macos")]
#[test]
fn japanese_paragraph_kerning_matches_chrome_dom_measurement() {
    let mut style = CssStyle::browser_default();
    style.font_family = "-apple-system, BlinkMacSystemFont, \"Hiragino Sans\", sans-serif".into();
    style.font_size = 16.0;
    let cases = [
        (
            "検索結果は通信環境や蔵書の更新状況によって表示順が変わる場合があり",
            526.093_75,
        ),
        (
            "ます。利用者が操作を繰り返しても、現在の検索条件と結果件数を画面上部",
            541.453_1,
        ),
        (
            "資料に付属するメディアや参考資料がある場合は、詳細欄にまとまりとして",
            541.125,
        ),
    ];
    for (text, expected) in cases {
        let default = measured_text_width(text, &style);
        style.font_feature_settings = Some("'kern' 1".into());
        let explicit = measured_text_width(text, &style);
        style.font_feature_settings = None;
        assert!(
            (default - expected).abs() <= 1.0 / 64.0,
            "Chrome DOM={expected}, default={default}, explicit kern={explicit}",
        );
    }
}

#[test]
fn unknown_font_family_uses_rasterizer_fallback_measurement() {
    let mut style = CssStyle::browser_default();
    style.font_family = "Definitely Missing Font".to_string();
    assert!(text_width("fallback", &style) > 0.0);
}

#[test]
fn heuristic_width_accounts_for_display_columns_and_letter_spacing() {
    let plain = CssStyle::browser_default();
    let mut spaced = plain.clone();
    spaced.letter_spacing = 2.0;

    assert!(heuristic_text_width("日本 A", &spaced) > heuristic_text_width("日本 A", &plain));
}

#[test]
fn invalid_fallback_svg_uses_deterministic_heuristic_width() {
    let mut style = CssStyle::browser_default();
    style.font_family = "Definitely Missing Font".to_string();

    assert_eq!(
        measured_text_width("\0", &style),
        heuristic_text_width("\0", &style)
    );
}

#[path = "text_metrics_measurement_status_tests.rs"]
mod measurement_status;
