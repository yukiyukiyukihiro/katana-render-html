use super::{CssAncestor, CssNthExpression, CssPseudoElement, CssSelector};

#[test]
fn selector_parser_rejects_invalid_combinators() {
    assert!(CssSelector::parse("main + p").is_none());
    assert!(CssSelector::parse("main ~ p").is_none());
    assert!(CssSelector::parse("main > > p").is_none());
}

#[test]
fn universal_selector_matches_every_element_with_zero_specificity() -> Result<(), String> {
    let selector = CssSelector::parse("*").ok_or("universal selector must parse")?;

    assert!(selector.matches("button", &Vec::new(), &[]));
    assert!(selector.matches("section", &Vec::new(), &[]));
    assert!(!selector.matches_static_snapshot("button", &Vec::new()));
    assert_eq!(selector.specificity(), 0);
    Ok(())
}

#[test]
fn bare_dynamic_pseudo_selectors_parse_without_a_tag_or_class() {
    for source in [
        ":hover",
        ":focus",
        ":focus-visible",
        ":disabled",
        ":not(:disabled)",
        ":checked",
        ":nth-child(2)",
    ] {
        assert!(CssSelector::parse(source).is_some(), "{source}");
    }
}

#[test]
fn pseudo_elements_are_terminal_and_add_type_specificity() -> Result<(), String> {
    let before = CssSelector::parse(".toggle:before").ok_or(":before must parse")?;
    let after = CssSelector::parse("li > a::after").ok_or("::after must parse")?;

    assert_eq!(before.pseudo_element(), Some(CssPseudoElement::Before));
    assert_eq!(before.specificity(), 11);
    assert_eq!(after.pseudo_element(), Some(CssPseudoElement::After));
    assert_eq!(after.specificity(), 3);
    assert!(CssSelector::parse("main::before > span").is_none());
    assert!(CssSelector::parse("main::before::after").is_none());
    Ok(())
}

#[test]
fn selector_parser_rejects_invalid_suffixes_and_attributes() {
    for selector in [
        ".bad!",
        "bad!",
        "li:nth-child(broken)",
        "li:nth-child(1.5)",
        "li:nth-child(2n+1.5)",
        "li:nth-child(2):nth-child(3)",
        "[data-state",
        "[data!=ready]",
        "[href^]",
        "[href^='value' extra]",
        "[href~='value']",
        "[href$='value']",
    ] {
        assert!(CssSelector::parse(selector).is_none(), "{selector}");
    }
}

#[test]
fn nth_child_handles_zero_overflow_and_implicit_offsets() -> Result<(), String> {
    let even = CssNthExpression::parse("2n").ok_or("2n must parse")?;

    assert!(even.matches(2));
    assert!(!even.matches(0));
    assert!(!even.matches(usize::MAX));
    Ok(())
}

#[test]
fn nth_child_matches_element_sibling_positions_and_ancestry() -> Result<(), String> {
    let odd =
        CssSelector::parse(".layer:nth-child(2n + 1)").ok_or("nth-child selector must parse")?;
    let bounded = CssSelector::parse("li:nth-child(-n+3)").ok_or("bounded selector must parse")?;
    let nested = CssSelector::parse("main:nth-child(2) > p:nth-child(even)")
        .ok_or("nested selector must parse")?;
    let attributes = attributes(&[("class", "layer")]);

    assert!(odd.matches_at("div", &attributes, &[], 1));
    assert!(!odd.matches_at("div", &attributes, &[], 2));
    assert!(odd.matches_at("div", &attributes, &[], 5));
    assert!(bounded.matches_at("li", &Vec::new(), &[], 3));
    assert!(!bounded.matches_at("li", &Vec::new(), &[], 4));
    assert!(nested.matches_at(
        "p",
        &Vec::new(),
        &[CssAncestor::new_at("main", &Vec::new(), 2)],
        4,
    ));
    assert_eq!(nested.specificity(), 22);
    Ok(())
}

#[test]
fn root_pseudo_class_matches_the_html_element_only() -> Result<(), String> {
    let selector = CssSelector::parse(":root").ok_or(":root selector must parse")?;

    assert!(selector.matches("html", &Vec::new(), &[]));
    assert!(!selector.matches("body", &Vec::new(), &[]));
    assert_eq!(selector.specificity(), 10);
    Ok(())
}

#[test]
fn hover_and_not_disabled_match_dynamic_element_state() -> Result<(), String> {
    let selector = CssSelector::parse(".nav button:hover:not(:disabled)")
        .ok_or("dynamic selector must parse")?;
    let ancestors = [CssAncestor::new_at_state(
        "div",
        &attributes(&[("class", "nav")]),
        1,
        false,
    )];

    assert!(selector.matches_at_state("button", &Vec::new(), &ancestors, 1, true));
    assert!(!selector.matches_at_state("button", &Vec::new(), &ancestors, 1, false));
    assert!(!selector.matches_at_state(
        "button",
        &attributes(&[("disabled", "")]),
        &ancestors,
        1,
        true,
    ));
    assert_eq!(selector.specificity(), 31);
    Ok(())
}

#[test]
fn type_pseudo_classes_use_same_tag_sibling_positions() -> Result<(), String> {
    let first = CssSelector::parse("span:first-of-type").ok_or("first selector")?;
    let last = CssSelector::parse("span:last-of-type").ok_or("last selector")?;
    let only = CssSelector::parse("span:only-of-type").ok_or("only selector")?;
    assert!(first.matches_at_with_type("span", &Vec::new(), &[], 2, 1, 2));
    assert!(!first.matches_at_with_type("span", &Vec::new(), &[], 1, 2, 2));
    assert!(last.matches_at_with_type("span", &Vec::new(), &[], 1, 2, 2));
    assert!(only.matches_at_with_type("span", &Vec::new(), &[], 1, 1, 1));
    assert!(!only.matches_at_with_type("span", &Vec::new(), &[], 1, 1, 2));
    assert_eq!(first.specificity(), 11);
    Ok(())
}

#[test]
fn body_selector_keeps_static_snapshot_inheritance_only() -> Result<(), String> {
    let selector = CssSelector::parse("body").ok_or("body selector must parse")?;
    let attributes = Vec::new();

    assert!(selector.matches("body", &attributes, &[]));
    assert!(!selector.matches("p", &attributes, &[]));
    assert!(selector.matches_static_snapshot("p", &attributes));
    assert_eq!(selector.static_snapshot_specificity(), 0);
    Ok(())
}

#[path = "html_css_selector_matches_attribute_tests.rs"]
mod matches_attribute;
use matches_attribute::attributes;
