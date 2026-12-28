use super::document::text_display_columns;
use super::style::CssStyle;
use super::text_measurement_diagnostic::{record_text_total_timing, start_text_total_timing};
use crate::markdown::svg_rasterize::{SvgRasterizeOps, TextSpacingTrim};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::collections::HashMap;

#[path = "text_width_persistent.rs"]
mod persistent;
use persistent::PersistentTextWidthCache;
#[path = "text_metrics_width.rs"]
mod width;

const MAX_CACHED_MEASUREMENTS: usize = 4096;
const SHA256_DIGEST_BYTES: usize = 32;

thread_local! {
    static TEXT_WIDTH_CACHE: RefCell<HashMap<TextMeasurementKey, f32>> = RefCell::new(HashMap::new());
    static PERSISTENT_TEXT_WIDTH_CACHE: RefCell<PersistentTextWidthCache> = RefCell::new(PersistentTextWidthCache::default());
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct TextMeasurementKey {
    text_sha256: [u8; SHA256_DIGEST_BYTES],
    font_context_sha256: [u8; SHA256_DIGEST_BYTES],
    font_size: u32,
    font_weight: u16,
    italic: bool,
    letter_spacing: u32,
    font_feature_sha256: Option<[u8; SHA256_DIGEST_BYTES]>,
    text_spacing_trim: TextSpacingTrim,
}

impl TextMeasurementKey {
    #[cfg(test)]
    fn new(text: &str, style: &CssStyle) -> Self {
        Self::with_trim(text, style, style.shaping_trim(true))
    }

    fn with_trim(text: &str, style: &CssStyle, trim: TextSpacingTrim) -> Self {
        Self {
            text_sha256: Sha256::digest(text.as_bytes()).into(),
            font_context_sha256: font_context_digest(style),
            font_size: style.font_size.to_bits(),
            font_weight: style.font_weight,
            italic: style.italic,
            letter_spacing: style.letter_spacing.to_bits(),
            font_feature_sha256: style
                .font_feature_settings
                .as_deref()
                .map(|value| Sha256::digest(value.as_bytes()).into()),
            text_spacing_trim: trim,
        }
    }
}

fn font_context_digest(style: &CssStyle) -> [u8; SHA256_DIGEST_BYTES] {
    let family = style.used_font_family().as_bytes();
    let mut digest = Sha256::new();
    digest.update(family.len().to_be_bytes());
    digest.update(family);
    if let Some(language) = style.effective_font_language() {
        digest.update(language.as_bytes());
    }
    digest.finalize().into()
}

pub(super) struct TextMeasurementCacheScope;

impl TextMeasurementCacheScope {
    pub(super) fn enter() -> Self {
        clear_measurements();
        Self
    }
}

impl Drop for TextMeasurementCacheScope {
    fn drop(&mut self) {
        clear_measurements();
    }
}

fn clear_measurements() {
    SvgRasterizeOps::clear_html_line_metrics_cache();
    /* WHY: font資源を更新した次の描画へ旧幅を持ち越さず、描画後にcache容量も解放する。 */
    TEXT_WIDTH_CACHE.with(|cache| *cache.borrow_mut() = HashMap::new());
}

pub(super) fn text_width(text: &str, style: &CssStyle) -> f32 {
    text_width_at_inline_end(text, style, true)
}

pub(super) fn text_width_at_inline_end(text: &str, style: &CssStyle, end: bool) -> f32 {
    let started = start_text_total_timing();
    let width = width::text_width_body(text, style, style.shaping_trim(end));
    record_text_total_timing(started);
    width
}

fn insert_bounded_measurement(
    cache: &mut HashMap<TextMeasurementKey, f32>,
    key: TextMeasurementKey,
    width: f32,
    maximum_entries: usize,
) {
    if cache.len() >= maximum_entries
        && let Some(evicted_key) = cache.keys().next().cloned()
    {
        cache.remove(&evicted_key);
    }
    cache.insert(key, width);
}

fn heuristic_text_width(text: &str, style: &CssStyle) -> f32 {
    let spacing = text.chars().count().saturating_sub(1) as f32 * style.letter_spacing;
    text_display_columns(text) as f32 * style.font_size * style.text_character_width_factor()
        + spacing
}

#[cfg(test)]
#[path = "text_metrics_persistent_tests.rs"]
mod persistent_tests;

#[cfg(test)]
#[path = "text_metrics_tests.rs"]
mod tests;
