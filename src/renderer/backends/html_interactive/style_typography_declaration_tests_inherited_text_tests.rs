use super::*;

#[test]
fn font_feature_settings_are_parsed_reset_and_inherited() {
    let mut style = CssStyle::browser_default();
    style.apply_typography_property("font-feature-settings", r#""palt" 1"#);
    assert_eq!(style.font_feature_settings.as_deref(), Some(r#""palt" 1"#));

    let inherited = CssStyle::from_attributes(&[], &style);
    assert_eq!(inherited.font_feature_settings, style.font_feature_settings);

    style.apply_typography_property("font-feature-settings", "normal");
    assert_eq!(style.font_feature_settings, None);
    style.apply_typography_property("font-feature-settings", "  ");
    assert_eq!(style.font_feature_settings, None);
}

#[test]
fn text_spacing_trim_is_typed_and_inherited() {
    let mut style = CssStyle::browser_default();
    assert_eq!(style.text_spacing_trim, CssTextSpacingTrim::Normal);
    style.apply_typography_property("text-spacing-trim", "space-all");
    assert_eq!(style.text_spacing_trim, CssTextSpacingTrim::SpaceAll);
    let inherited = style.inherited_text_style();
    assert_eq!(inherited.text_spacing_trim, CssTextSpacingTrim::SpaceAll);
    style.apply_typography_property("text-spacing-trim", "normal");
    assert_eq!(style.text_spacing_trim, CssTextSpacingTrim::Normal);
    style.apply_typography_property("text-spacing-trim", "space-all");
    style.apply_typography_property("text-spacing-trim", "inherit");
    assert_eq!(style.text_spacing_trim, CssTextSpacingTrim::SpaceAll);
    let child = CssStyle::from_attributes(
        &[("style".to_string(), "text-spacing-trim: unset".to_string())],
        &style,
    );
    assert_eq!(child.text_spacing_trim, CssTextSpacingTrim::SpaceAll);
    style.apply_typography_property("text-spacing-trim", "initial");
    assert_eq!(style.text_spacing_trim, CssTextSpacingTrim::Normal);
}

#[test]
fn white_space_nowrap_is_parsed_and_inherited() {
    let mut style = CssStyle::browser_default();
    style.apply_typography_property("white-space", "nowrap");
    assert_eq!(style.white_space, CssWhiteSpace::NoWrap);

    let inherited = CssStyle::from_attributes(&[], &style);
    assert_eq!(inherited.white_space, CssWhiteSpace::NoWrap);

    style.apply_typography_property("white-space", "normal");
    assert_eq!(style.white_space, CssWhiteSpace::Normal);
    style.apply_typography_property("white-space", "unsupported");
    assert_eq!(style.white_space, CssWhiteSpace::Normal);
}

#[test]
fn unrepresented_text_wrapping_declarations_are_inherited_without_changing_render_style() {
    let mut style = CssStyle::browser_default();
    style.apply_typography_property("white-space", "pre-wrap");
    assert_eq!(style.white_space, CssWhiteSpace::Normal);
    assert!(style.text_wrap_provenance.has_unrepresented_white_space);
    assert!(
        !style
            .text_wrap_provenance
            .supports_positioned_intrinsic_widths()
    );

    let inherited_white_space = CssStyle::from_attributes(&[], &style);
    assert!(
        inherited_white_space
            .text_wrap_provenance
            .has_unrepresented_white_space
    );
}

#[test]
fn text_wrap_declarations_are_inherited_as_unsupported_intrinsic_provenance() {
    let mut style = CssStyle::browser_default();
    style.apply_typography_property("text-wrap", "balance");
    let inherited_text_wrap = CssStyle::from_attributes(&[], &style);
    assert!(
        inherited_text_wrap
            .text_wrap_provenance
            .has_text_wrap_declaration
    );
    assert!(
        !inherited_text_wrap
            .text_wrap_provenance
            .supports_positioned_intrinsic_widths()
    );

    style.apply_typography_property("text-wrap-mode", "nowrap");
    assert!(style.text_wrap_provenance.has_text_wrap_declaration);
}

#[test]
fn text_align_handles_justify_center_and_right_and_unknown() {
    let mut style = CssStyle::browser_default();
    style.apply_typography_property("text-align", "justify");
    assert_eq!(style.text_align, CssTextAlign::Justify);
    style.apply_typography_property("text-align", "end");
    assert_eq!(style.text_align, CssTextAlign::End);
    style.apply_typography_property("text-align", "left");
    assert_eq!(style.text_align, CssTextAlign::Start);

    style.apply_typography_property("text-align", "unsupported");
    assert_eq!(style.text_align, CssTextAlign::Start);
}

#[test]
fn letter_spacing_resolves_normal_and_signed_values() {
    let mut style = CssStyle::browser_default();

    style.apply_typography_property("letter-spacing", "normal");
    assert_eq!(style.letter_spacing, 0.0);

    style.apply_typography_property("letter-spacing", "-0.5px");
    assert_eq!(style.letter_spacing, FONT_SPACING_NEGATIVE_HALF);
}

#[test]
fn text_transform_is_parsed_inherited_and_applied_to_unicode_text() {
    let mut style = CssStyle::browser_default();
    style.apply_typography_property("text-transform", "uppercase");
    assert_eq!(style.text_transform, CssTextTransform::Uppercase);
    assert_eq!(style.transformed_text("LibreChat ß"), "LIBRECHAT SS");

    let inherited = CssStyle::from_attributes(&[], &style);
    assert_eq!(inherited.text_transform, CssTextTransform::Uppercase);

    style.apply_typography_property("text-transform", "capitalize");
    assert_eq!(style.transformed_text("hello rust"), "Hello Rust");
    style.apply_typography_property("text-transform", "lowercase");
    assert_eq!(style.transformed_text("KRR"), "krr");
    style.apply_typography_property("text-transform", "unsupported");
    assert_eq!(style.transformed_text("KRR"), "krr");
    style.apply_typography_property("text-transform", "none");
    assert_eq!(style.transformed_text("KRR"), "KRR");
}
