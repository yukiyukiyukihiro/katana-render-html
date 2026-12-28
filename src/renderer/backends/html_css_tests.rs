use super::super::html_css_cascade::resolve_css_variables;
use super::super::html_document::{HtmlDocument, HtmlDocumentNode};
use super::{CssPseudoElement, CssPseudoRequest, HtmlAttributes, StaticCss};

#[test]
fn interactive_css_rule_cache_replaces_changed_source() {
    let cache = super::InteractiveRulesCache::default();
    let original = format!(
        "{}p {{ color: red; }}",
        super::INTERACTIVE_USER_AGENT_STYLES
    );
    let changed = format!(
        "{}p {{ color: var(--accent); }}",
        super::INTERACTIVE_USER_AGENT_STYLES
    );
    let (first, first_has_variables) = cache.rules(original.clone());
    let (second, _) = cache.rules(original);
    assert!(std::rc::Rc::ptr_eq(&first, &second));
    assert!(!first_has_variables);
    let (updated, updated_has_variables) = cache.rules(changed);
    assert!(!std::rc::Rc::ptr_eq(&first, &updated));
    assert!(updated_has_variables);
}

use std::collections::{HashMap, HashSet};

#[test]
fn nth_child_cascade_uses_element_sibling_order_not_text_nodes() {
    let document = HtmlDocument::parse(
        "<style>.layer { color: red; }.layer:nth-child(3) { color: blue; }</style><main>\n<div id=first class=layer>A</div>\n<span>B</span>\n<div id=third class=layer>C</div>\n</main>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());

    assert_eq!(
        find_style_for_id(&nodes, "first").as_deref(),
        Some("color: red")
    );
    assert_eq!(
        find_style_for_id(&nodes, "third").as_deref(),
        Some("color: blue")
    );
}

#[test]
fn css_variables_resolve_nested_values_fallbacks_and_cycles() {
    let custom = HashMap::from([
        ("--a".to_string(), "var(--b)".to_string()),
        ("--b".to_string(), "12px".to_string()),
        ("--cycle".to_string(), "var(--cycle)".to_string()),
    ]);

    assert_eq!(
        resolve_css_variables("calc(var(--a) + 2px)", &custom, &mut HashSet::new()),
        Some("calc(12px + 2px)".to_string())
    );
    assert_eq!(
        resolve_css_variables("var(--missing, red)", &custom, &mut HashSet::new()),
        Some("red".to_string())
    );
    assert_eq!(
        resolve_css_variables("var(--cycle)", &custom, &mut HashSet::new()),
        None
    );
}

#[test]
fn pseudo_style_is_unavailable_in_static_mode() {
    let document = HtmlDocument::parse("<style>div:before { content: 'x' }</style><div>Test</div>");
    let css = StaticCss::from_document(&document.document);
    let style = css.pseudo_style_at_state(CssPseudoRequest {
        tag: "div",
        attributes: &HtmlAttributes::new(),
        ancestors: &[],
        inheritance_ancestors: &[],
        sibling_index: 1,
        sibling_type_index: 1,
        sibling_type_count: 1,
        hovered: false,
        focused: false,
        focus_visible: false,
        pseudo_element: CssPseudoElement::Before,
    });

    assert!(style.is_none());
}

fn find_style_for_id(nodes: &[HtmlDocumentNode], target_id: &str) -> Option<String> {
    nodes.iter().find_map(|node| match node {
        HtmlDocumentNode::Element {
            attributes,
            children,
            ..
        } => {
            let matches = attributes
                .iter()
                .any(|(name, value)| name == "id" && value == target_id);
            if matches {
                attributes
                    .iter()
                    .find(|(name, _)| name == "style")
                    .map(|(_, value)| value.clone())
            } else {
                find_style_for_id(children, target_id)
            }
        }
        HtmlDocumentNode::Text(_) => None,
    })
}

#[path = "html_css_author_style_tests.rs"]
mod author_style;
