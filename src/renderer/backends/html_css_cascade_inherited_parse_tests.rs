use crate::renderer::backends::html_css_cascade::select_declaration;
use crate::renderer::backends::html_css_rule::parse_declarations;

#[test]
fn invalid_color_does_not_replace_a_prior_inline_color() {
    let mut selected = Vec::new();
    for (order, declaration) in parse_declarations("color:#123456;color:invalid")
        .iter()
        .enumerate()
    {
        select_declaration(
            &mut selected,
            declaration,
            u16::MAX,
            usize::MAX,
            order,
            true,
        );
    }

    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].value, "#123456");
}

#[test]
fn color_selection_keeps_css_wide_and_modern_color_syntax() {
    for value in [
        "inherit",
        "unset",
        "currentColor",
        "lab(50% 0 0)",
        "oklab(0.5 0 0)",
        "color(display-p3 1 0 0)",
        "VAR(--theme-color)",
    ] {
        assert!(super::is_valid_color_declaration(value), "{value}");
    }
    assert!(!super::is_valid_color_declaration("invalid"));
}

#[test]
fn inherited_custom_properties_preserve_escaped_names_and_omit_ordinary_styles() {
    assert!(super::inherited_custom_declarations("font-size: 16px; color: green").is_empty());
    let declarations = super::inherited_custom_declarations(r"\2d\2d marker: green; color: red");
    assert_eq!(declarations.len(), 1);
    assert_eq!(declarations[0].name, "--marker");
    assert_eq!(declarations[0].value, "green");
}
