use super::*;

#[test]
fn text_overflow_smaller_than_one_pixel_still_wraps() {
    let style = CssStyle::browser_default();
    let width = text_width("資料", &style) - 0.5;
    assert_eq!(wrap_text_with_style("資料", width, &style), ["資", "料"]);
}

#[test]
fn styled_wrapping_uses_shaped_font_width_and_preserves_unbreakable_segments() {
    let mut style = CssStyle::browser_default();
    style.font_family = "Noto Sans".to_string();
    style.font_size = 42.842;
    style.letter_spacing = 0.42842;
    style.font_weight = 700;
    style.font_feature_settings = Some(r#""palt" 1"#.to_string());
    let title =
        "Fictional archive service records documents and classifications for public browsing";

    assert_eq!(
        wrap_text_with_style(
            title,
            text_width(
                "Fictional archive service records documents and classifications",
                &style
            ) + 0.5,
            &style
        ),
        [
            "Fictional archive service records documents and classifications",
            "for public browsing"
        ]
    );
    assert_eq!(wrap_text_with_style("abcdef", 1.0, &style), ["abcdef"]);
    assert_eq!(
        wrap_text_with_style("first\n\nthird", 1230.0, &style),
        ["first", "", "third"]
    );
}

#[test]
fn fitting_styled_line_keeps_its_complete_text() {
    let style = CssStyle::browser_default();
    let text = "性能回帰フィクスチャ 1744";
    let measured = text_width(text, &style);

    assert_eq!(wrap_text_with_style(text, measured + 1.0, &style), [text]);
}

#[test]
fn fitting_line_preserves_consumed_newline_and_geometry() {
    let style = CssStyle::browser_default();
    let first_line = "性能回帰フィクスチャ 1744";
    let text = format!("{first_line}\n次の行");
    let width = text_width(first_line, &style) + 1.0;

    let (line, consumed) = take_styled_line(&text, width, &style);

    assert_eq!(line, first_line);
    assert_eq!(consumed, first_line.len() + "\n".len());
    assert!(text_width(&line, &style) <= width);
    assert_eq!(
        wrap_text_with_style(&text, width, &style),
        [first_line, "次の行"]
    );
}

#[test]
fn first_unbreakable_token_moves_to_continuing_line_without_character_split() {
    let style = CssStyle::browser_default();
    let initial_width = text_width("v", &style) + TEXT_FIT_EPSILON;
    let continuing_width = text_width("v3.0", &style) + TEXT_FIT_EPSILON;

    assert_eq!(
        wrap_text_with_initial_width("v3.0", initial_width, continuing_width, &style),
        ["", "v3.0"]
    );
}

#[test]
fn overwide_output_token_overflows_once_and_consumes_a_following_newline() {
    let style = CssStyle::browser_default();
    let width = text_width("短い", &style) + TEXT_FIT_EPSILON;
    let token = "focusVisibleKeyboard";
    assert_eq!(
        wrap_text_with_style(&format!("短い {token}\n次"), width, &style),
        ["短い", token, "次"]
    );
    let mut break_word = style;
    break_word.apply_typography_property("overflow-wrap", "break-word");
    assert_eq!(wrap_text_with_style("abcdef", 1.0, &break_word).len(), 6);
}

#[test]
fn first_unbreakable_token_defers_even_when_following_words_need_another_line() {
    let style = CssStyle::browser_default();
    let initial_width = text_width("v", &style) + TEXT_FIT_EPSILON;
    let continuing_width = text_width("v3.0 remaining", &style) + TEXT_FIT_EPSILON;

    assert_eq!(
        wrap_text_with_initial_width(
            "v3.0 remaining words",
            initial_width,
            continuing_width,
            &style
        ),
        ["", "v3.0 remaining", "words"]
    );
}

#[test]
fn leading_nbsp_keeps_the_nonbreaking_token_together_on_continuing_line() {
    let style = CssStyle::browser_default();
    let text = "\u{00a0}v3.0";
    let initial_width = text_width("v", &style) + TEXT_FIT_EPSILON;
    let continuing_width = text_width(text, &style) + TEXT_FIT_EPSILON;

    assert_eq!(
        wrap_text_with_initial_width(text, initial_width, continuing_width, &style),
        ["", text]
    );
}

#[test]
fn inline_wrapping_uses_remaining_first_line_then_the_complete_width() {
    let style = CssStyle::browser_default();
    let lines = wrap_text_with_initial_width(
        " next remaining words",
        text_width(" next ", &style) + 0.5,
        text_width("remaining words", &style) + 0.5,
        &style,
    );

    assert_eq!(lines, [" next", "remaining words"]);
}
