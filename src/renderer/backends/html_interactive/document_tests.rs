use super::*;
use crate::renderer::backends::html_document::HtmlDocumentNode;
use std::collections::HashMap;

#[test]
fn auto_kana_breaks_match_chrome_without_breaking_joiner_controls() {
    let style = CssStyle::browser_default();
    let width = text_width("レビュ", &style) + TEXT_FIT_EPSILON;
    assert_eq!(
        wrap_text_with_style("レビュー中", width, &style),
        ["レビュ", "ー中"]
    );
    assert_eq!(
        super::css_auto_linebreak_ends("レ\u{2060}ュ"),
        ["レ\u{2060}ュ".len()]
    );
    assert!(!super::css_auto_linebreak_ends("日本、").contains(&"日本".len()));
    assert_eq!(
        super::css_auto_linebreak_ends("日本"),
        ["日".len(), "日本".len()]
    );
}

#[test]
fn single_border_color_rejects_invalid_color_functions() {
    assert_eq!(single_border_color("hwb(bogus)"), None);
    assert_eq!(single_border_color("rgb(bogus)"), None);
}

#[test]
fn auto_line_break_does_not_split_slash_before_letters() {
    for text in ["https://alpha.example/path", "23/Jan/2024", "/src/main.rs"] {
        let ends = super::css_auto_linebreak_ends(text);
        let forbidden_ends = text
            .match_indices('/')
            .map(|(offset, slash)| offset + slash.len())
            .filter(|&end| text[end..].chars().next().is_some_and(is_css_letter));
        for end in forbidden_ends {
            assert!(!ends.contains(&end), "{text:?}: {ends:?}");
        }
    }
    assert!(!super::css_auto_linebreak_ends("https://documents").contains(&"https:/".len()));
}

#[test]
fn slash_breaks_before_non_letters_and_forced_lines_remain_available() {
    assert_eq!(super::suppress_slash_letter_breaks("a/1", vec![2]), [2]);
    let style = CssStyle::browser_default();
    let width = text_width("https://alpha.example/path", &style) + TEXT_FIT_EPSILON;
    assert_eq!(
        wrap_text_with_initial_width(
            "https://alpha.example/path",
            text_width("https://", &style) + TEXT_FIT_EPSILON,
            width,
            &style
        ),
        ["", "https://alpha.example/path"]
    );
    assert_eq!(
        wrap_text_with_initial_width("https://alpha\nbeta", width, width, &style),
        ["https://alpha", "beta"]
    );
}

#[test]
fn css_value_components_respects_nested_function_depth() {
    let components = css_value_components("  linear-gradient(red, blue)   1px solid  ");
    assert_eq!(
        components,
        vec!["linear-gradient(red, blue)", "1px", "solid"]
    );
}

#[test]
fn mixed_japanese_latin_palt_wrap_uses_selected_face_metrics() {
    let mut style = CssStyle::browser_default();
    style.font_family =
        "\"Noto Sans JP\", \"Hiragino Kaku Gothic ProN\", \"Hiragino Sans\", \"Yu Gothic\", Meiryo, system-ui, sans-serif".to_string();
    style.font_size = 20.0;
    style.font_weight = 400;
    style.line_height = 33.0;
    style.font_feature_settings = Some(r#""palt" 1"#.to_string());
    let text = "架空の資料整理サービスでは、Local Index v2 による分類候補を確認し、担当者が登録内容と公開範囲を決定する";
    let first_line = "架空の資料整理サービスでは、";
    let measured = text_width(first_line, &style);
    let lines = wrap_text_with_style(text, measured + 0.5, &style);

    assert!(measured > 0.0, "{measured}");
    assert_eq!(lines.first().map(String::as_str), Some(first_line));
    assert!(lines.len() > 1, "{lines:?}");
}

#[cfg(target_os = "macos")]
#[test]
fn mixed_japanese_latin_palt_wrap_matches_mac_browser_line_rects() {
    let mut style = CssStyle::browser_default();
    style.font_family =
        "\"Noto Sans JP\", \"Hiragino Kaku Gothic ProN\", \"Hiragino Sans\", \"Yu Gothic\", Meiryo, system-ui, sans-serif".to_string();
    style.font_size = 20.0;
    style.font_weight = 400;
    style.line_height = 33.0;
    style.font_feature_settings = Some(r#""palt" 1"#.to_string());
    let text = "架空の資料整理サービスでは、Local Index v2 による分類候補を確認し、担当者が登録内容と公開範囲を決定する";

    assert!((text_width("架空の資料整理サービスでは、", &style) - 261.265_63).abs() < 0.75);
    assert_eq!(
        wrap_text_with_style(text, 288.671_88, &style),
        [
            "架空の資料整理サービスでは、",
            "Local Index v2 による分類候補",
            "を確認し、担当者が登録内容と公",
            "開範囲を決定する",
        ]
    );
}

#[path = "document_line_token_tests.rs"]
mod line_token;

#[path = "document_preserve_rows_tests.rs"]
mod preserve_rows;
