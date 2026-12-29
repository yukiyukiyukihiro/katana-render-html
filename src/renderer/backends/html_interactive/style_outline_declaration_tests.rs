use super::{CssBorderStyle, CssStyle};

#[test]
fn duplicate_outline_components_leave_previous_declaration_intact() {
    let mut style = CssStyle::browser_default();
    style.apply("outline", "2px solid red");
    let expected = style.outline.clone();
    style.apply("outline", "2px 3px solid red");
    assert_eq!(style.outline, expected);
    style.apply("outline", "2px solid red blue");
    assert_eq!(style.outline, expected);
    style.apply("outline", "initial");
    assert_eq!(
        style.outline.as_ref().map(|outline| outline.style),
        Some(CssBorderStyle::None)
    );
}

#[test]
fn outline_shorthand_is_atomic_and_not_inherited() {
    let mut parent = CssStyle::browser_default();
    parent.apply("outline", "3px solid #2878c8");
    let expected = parent.outline.clone();
    parent.apply("outline", "4px solid invalid-color");
    assert_eq!(parent.outline, expected);
    parent.apply("outline", "4 solid red");
    assert_eq!(parent.outline, expected);
    let child = CssStyle::from_element("span", &[], &parent);
    assert!(child.outline.is_none());
    parent.apply("outline", "none");
    assert_eq!(
        parent.outline.as_ref().map(|outline| outline.style),
        Some(CssBorderStyle::None)
    );
}

#[test]
fn outline_width_keywords_and_zero_are_resolved() {
    const THIN_OUTLINE: f32 = 1.0;
    const MEDIUM_OUTLINE: f32 = 3.0;
    let mut style = CssStyle::browser_default();
    for (value, expected) in [
        ("thin", THIN_OUTLINE),
        ("medium", MEDIUM_OUTLINE),
        ("0", 0.0),
    ] {
        style.apply("outline-width", value);
        assert_eq!(
            style.outline.as_ref().map(|outline| outline.width),
            Some(expected)
        );
    }
}

#[test]
fn outline_longhands_reset_independently_and_reject_invalid_values() -> Result<(), String> {
    let mut style = CssStyle::browser_default();
    style.apply("outline", "thick dashed red");
    style.apply("outline-width", "initial");
    style.apply("outline-style", "unset");
    style.apply("outline-color", "initial");
    let outline = style.outline.as_ref().ok_or("missing outline")?;
    assert_eq!(outline.width, 3.0);
    assert_eq!(outline.style, CssBorderStyle::None);
    assert!(outline.style_explicit && outline.color_explicit);
    assert_eq!(outline.color, None);
    let before = style.outline.clone();
    style.apply("outline", "");
    assert_eq!(style.outline, before);
    style.apply("outline-color", "currentcolor");
    assert_eq!(
        style
            .outline
            .as_ref()
            .and_then(|outline| outline.color.as_ref()),
        None
    );
    Ok(())
}
