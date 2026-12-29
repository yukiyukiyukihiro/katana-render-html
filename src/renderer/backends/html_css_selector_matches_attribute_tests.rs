use super::*;

#[test]
fn disabled_pseudo_class_matches_the_boolean_attribute() -> Result<(), String> {
    let selector = CssSelector::parse("button:disabled").ok_or(":disabled selector must parse")?;

    assert!(selector.matches("button", &attributes(&[("disabled", "")]), &[]));
    assert!(!selector.matches("button", &attributes(&[]), &[]));
    assert_eq!(selector.specificity(), 11);
    Ok(())
}

#[test]
fn checked_pseudo_class_matches_the_boolean_attribute() -> Result<(), String> {
    let selector = CssSelector::parse("input:checked").ok_or(":checked selector must parse")?;

    assert!(selector.matches("input", &attributes(&[("checked", "")]), &[]));
    assert!(!selector.matches("input", &attributes(&[]), &[]));
    assert_eq!(selector.specificity(), 11);
    Ok(())
}

#[test]
fn attribute_selector_with_scheme_url_matches_stylesheet_selector() -> Result<(), String> {
    let selector = CssSelector::parse("[href=\"https://example.com\"]")
        .ok_or("attribute selector must parse")?;
    let attributes = attributes(&[("href", "https://example.com")]);

    assert!(selector.matches("a", &attributes, &[]));
    Ok(())
}

#[test]
fn attribute_selector_with_scheme_url_matches_query_selector() -> Result<(), String> {
    let selector = CssSelector::parse("a[href=\"https://example.com\"]")
        .ok_or("attribute selector must parse")?;
    let ancestors = vec![ancestor("body", &[])];
    let attributes = attributes(&[("href", "https://example.com")]);

    assert!(selector.matches("a", &attributes, &ancestors));
    Ok(())
}

#[test]
fn attribute_prefix_selector_matches_nonempty_decoded_prefix_only() -> Result<(), String> {
    let selector =
        CssSelector::parse("a[href^='#']").ok_or("prefix attribute selector must parse")?;
    assert!(selector.matches("a", &attributes(&[("href", "#section")]), &[]));
    assert!(!selector.matches("a", &attributes(&[("href", "section#")]), &[]));
    assert!(!selector.matches("a", &attributes(&[]), &[]));

    let empty = CssSelector::parse("a[href^='']").ok_or("empty prefix selector must parse")?;
    assert!(!empty.matches("a", &attributes(&[("href", "section")]), &[]));
    assert!(!empty.matches("a", &attributes(&[("href", "")]), &[]));

    let escaped_close =
        CssSelector::parse(r"a[href^='a\]b']").ok_or("quoted closing bracket must parse")?;
    assert!(escaped_close.matches("a", &attributes(&[("href", "a]bc")]), &[]));
    let escaped_value =
        CssSelector::parse(r"a[href^='a\62 ']").ok_or("escaped prefix value must parse")?;
    assert!(escaped_value.matches("a", &attributes(&[("href", "abc")]), &[]));
    Ok(())
}

#[test]
fn navigation_toc_prefix_selector_matches_descendant_link() -> Result<(), String> {
    let selector = CssSelector::parse(".sidebar .toc-item[href^='#']")
        .ok_or("TOC attribute prefix selector must parse")?;
    let sidebar = [ancestor("nav", &[("class", "sidebar")])];
    let link = attributes(&[("class", "toc-item"), ("href", "#section")]);

    assert!(selector.matches("a", &link, &sidebar));
    assert!(!selector.matches(
        "a",
        &attributes(&[("class", "toc-item"), ("href", "section")]),
        &sidebar
    ));
    Ok(())
}

#[test]
fn compound_child_and_descendant_selectors_match_ancestry() -> Result<(), String> {
    let selector = CssSelector::parse("main > section.card[data-state=ready] p.message.emphasis")
        .ok_or("selector must parse")?;
    let ancestors = vec![
        ancestor("html", &[]),
        ancestor("body", &[]),
        ancestor("main", &[]),
        ancestor("section", &[("class", "card"), ("data-state", "ready")]),
    ];
    let attributes = attributes(&[("class", "message emphasis")]);

    assert!(selector.matches("p", &attributes, &ancestors));
    assert_eq!(selector.specificity(), 43);
    Ok(())
}

#[test]
fn descendant_selector_does_not_match_a_child_below_its_terminal_compound() -> Result<(), String> {
    let selector = CssSelector::parse("#filters li").ok_or("selector must parse")?;
    let list_ancestors = [ancestor("ul", &[("id", "filters")])];
    let anchor_ancestors = [ancestor("ul", &[("id", "filters")]), ancestor("li", &[])];

    assert!(selector.matches("li", &Vec::new(), &list_ancestors));
    assert!(!selector.matches("a", &Vec::new(), &anchor_ancestors));
    Ok(())
}

#[test]
fn selector_matching_rejects_compound_mismatches() -> Result<(), String> {
    let selector = CssSelector::parse("button.primary#submit[data-action=save]")
        .ok_or("compound selector must parse")?;
    let attributes = attributes(&[
        ("class", "primary selected"),
        ("id", "submit"),
        ("data-action", "save"),
    ]);

    assert!(selector.matches("button", &attributes, &[]));
    assert!(!selector.matches("a", &attributes, &[]));
    Ok(())
}

fn ancestor(tag: &str, values: &[(&str, &str)]) -> CssAncestor {
    CssAncestor::new(tag, &attributes(values))
}

pub(super) fn attributes(values: &[(&str, &str)]) -> Vec<(String, String)> {
    values
        .iter()
        .map(|(name, value)| ((*name).to_string(), (*value).to_string()))
        .collect()
}
