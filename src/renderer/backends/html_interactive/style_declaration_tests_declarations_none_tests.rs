use super::*;

#[test]
fn list_style_none_is_inherited_and_can_be_restored() {
    let mut parent = CssStyle::browser_default();
    parent.apply("list-style", "none");
    assert!(parent.list_style_none);

    let child = CssStyle::from_attributes(&[], &parent);
    assert!(child.list_style_none);

    parent.apply("list-style-type", "disc");
    assert!(!parent.list_style_none);
    parent.apply("list-style", "invalid");
    assert!(!parent.list_style_none);
    parent.apply("list-style", "initial");
    assert!(!parent.list_style_none);
}

#[test]
fn positioning_declarations_handle_auto_invalid_and_inline_grid() {
    let mut style = CssStyle::browser_default();
    style.apply("z-index", "4");
    style.apply("z-index", "auto");
    assert!(style.z_index.is_none());

    style.apply("z-index", "invalid");
    style.apply("position", "invalid");
    assert_eq!(style.position, CssPosition::Static);

    style.apply("display", "inline-grid");
    assert_eq!(style.display, taffy::style::Display::Grid);
    assert!(style.inline_block);
    assert!(style.inline_atomic);
}

#[test]
fn float_declarations_accept_left_right_and_none_without_inheritance() {
    let mut style = CssStyle::browser_default();
    style.apply("float", "left");
    assert_eq!(style.float, CssFloat::Left);
    assert_eq!(CssStyle::from_attributes(&[], &style).float, CssFloat::None);

    style.apply("float", "right");
    assert_eq!(style.float, CssFloat::Right);
    style.apply("float", "invalid");
    assert_eq!(style.float, CssFloat::Right);
    style.apply("float", "none");
    assert_eq!(style.float, CssFloat::None);
}

#[test]
fn clear_declarations_accept_sides_and_keep_invalid_values() {
    let mut style = CssStyle::browser_default();
    style.apply("clear", "left");
    assert_eq!(style.clear, CssClear::Left);
    assert_eq!(CssStyle::from_attributes(&[], &style).clear, CssClear::None);

    style.apply("clear", "both");
    assert_eq!(style.clear, CssClear::Both);
    style.apply("clear", "invalid");
    assert_eq!(style.clear, CssClear::Both);
    style.apply("clear", "none");
    assert_eq!(style.clear, CssClear::None);

    style.apply("clear", "both");
    style.apply("clear", "revert");
    assert_eq!(style.clear, CssClear::None);
    style.apply("clear", "both");
    style.apply("clear", "revert-layer");
    assert_eq!(style.clear, CssClear::None);
}

#[test]
fn clear_cascade_resets_or_inherits_without_leaking_to_children() {
    let mut parent = CssStyle::browser_default();
    parent.apply("clear", "left");
    let inherit = CssStyle::from_attributes(&[("style".into(), "clear:inherit".into())], &parent);
    let initial = CssStyle::from_attributes(&[("style".into(), "clear:initial".into())], &parent);
    let unset = CssStyle::from_attributes(&[("style".into(), "clear:unset".into())], &parent);

    assert_eq!(inherit.clear, CssClear::Left);
    assert_eq!(initial.clear, CssClear::None);
    assert_eq!(unset.clear, CssClear::None);
    assert_eq!(
        CssStyle::from_attributes(&[], &parent).clear,
        CssClear::None
    );
}

#[test]
fn appearance_and_rotation_are_parsed_without_inheritance() {
    let mut style = CssStyle::browser_default();
    style.apply("appearance", "none");
    style.apply("-webkit-transform", "rotate(0.25turn)");

    assert!(style.appearance_none);
    assert_eq!(style.rotation_degrees, DEFAULT_ROTATION_DEGREES);
    let child = CssStyle::from_attributes(&[], &style);
    assert!(!child.appearance_none);
    assert_eq!(child.rotation_degrees, 0.0);

    style.apply("transform", "rotate(3.1415927rad)");
    assert!((style.rotation_degrees - 180.0).abs() < INVALID_ROTATION_EPSILON);
    style.apply("transform", "invalid");
    assert!((style.rotation_degrees - 180.0).abs() < INVALID_ROTATION_EPSILON);
    style.apply("transform", "none");
    style.apply("appearance", "auto");
    assert_eq!(style.rotation_degrees, 0.0);
    assert!(!style.appearance_none);
}
