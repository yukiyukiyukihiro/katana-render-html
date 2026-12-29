use super::*;

#[test]
fn invalid_svg_variable_declaration_does_not_publish_empty_style() {
    use crate::renderer::backends::html_css_rule::CssRuleMatchState;
    let document = HtmlDocument::parse("<svg><rect id='target'/></svg>");
    let css = StaticCss::from_document(&document.document);
    let attributes = vec![
        ("id".to_owned(), "target".to_owned()),
        ("style".to_owned(), "fill: var(--missing)".to_owned()),
    ];
    let state = CssRuleMatchState::element_with_type("rect", &attributes, &[], 1, 1, 1, false);
    let (computed, overrides) = css.apply_with_svg_variable_overrides(state);
    assert_eq!(computed, vec![("id".to_owned(), "target".to_owned())]);
    assert!(overrides.is_empty());
}

#[test]
fn author_control_styles_override_browser_defaults() -> Result<(), String> {
    let document = HtmlDocument::parse(
        "<style>* { font-size: 18px; } button { border: 0; background: #123456; text-align: left; }</style><button>Action</button>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let style = find_style_attribute(&nodes, "button").ok_or("missing button styles")?;
    assert!(style.contains("font-size: 18px"), "{style}");
    assert!(style.contains("#123456"), "{style}");
    assert!(style.contains("text-align: left"), "{style}");
    assert!(!style.contains("#efefef"), "{style}");
    Ok(())
}

#[test]
fn author_universal_reset_overrides_user_agent_body_margin() -> Result<(), String> {
    let document = HtmlDocument::parse(
        "<style>*, *::before, *::after { margin: 0; padding: 0; }</style><p>Reset</p>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let style = find_style_attribute(&nodes, "body").ok_or("missing body styles")?;
    assert!(style.contains("margin-left: 0"), "{style}");
    assert!(!style.contains("8px"), "{style}");
    Ok(())
}

#[test]
fn longhand_padding_is_resolved_before_shorthand() {
    let document = HtmlDocument::parse(
        "<style>.card { padding-left: 20px; } div { padding: 0; }</style>prefix<div class='card'>A</div>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let style = find_style_attribute(&nodes, "div");

    assert_eq!(
        style.as_deref(),
        Some("padding-left: 20px; padding-top: 0; padding-right: 0; padding-bottom: 0")
    );
}

#[test]
fn later_longhand_wins_after_an_intervening_shorthand() {
    let document = HtmlDocument::parse(
        "<style>.card { padding-left: 20px; padding: 0; padding-left: 10px; }</style><div class='card'>A</div>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let style = find_style_attribute(&nodes, "div");

    assert_eq!(
        style.as_deref(),
        Some("padding-left: 10px; padding-top: 0; padding-right: 0; padding-bottom: 0")
    );
}

#[test]
fn comma_separated_tag_reset_participates_in_the_author_cascade() {
    let document = HtmlDocument::parse(
        "<style>h1, h2, p { margin: 0; } .heading { margin-bottom: 20px; }</style><h1 class=heading>Title</h1>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let style = find_style_attribute(&nodes, "h1");

    assert!(
        style.as_ref().is_some_and(|style| {
            style.contains("margin-top: 0")
                && style.contains("margin-right: 0")
                && style.contains("margin-bottom: 20px")
                && style.contains("margin-left: 0")
        }),
        "tag reset was missing from computed style: {style:?}"
    );
}

#[test]
fn important_inline_and_custom_properties_follow_cascade_precedence() {
    let document = HtmlDocument::parse(
        "<style>:root { --accent: #123456; } .card { color: red !important; } #card { color: blue; }</style><div id=card class=card style='color: var(--accent)'>A</div>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let style = find_style_attribute(&nodes, "div");
    assert!(
        style.as_ref().is_some_and(|style| {
            style.contains("color: red") && style.contains("--accent: #123456")
        }),
        "computed style did not preserve cascade precedence: {style:?}"
    );
}

fn find_style_attribute(nodes: &[HtmlDocumentNode], target_tag: &str) -> Option<String> {
    nodes.iter().find_map(|node| match node {
        HtmlDocumentNode::Element {
            tag,
            attributes,
            children,
            ..
        } => {
            if tag == target_tag {
                attributes
                    .iter()
                    .find(|(name, _)| name == "style")
                    .map(|(_, value)| value.clone())
            } else {
                find_style_attribute(children, target_tag)
            }
        }
        HtmlDocumentNode::Text(_) => None,
    })
}
