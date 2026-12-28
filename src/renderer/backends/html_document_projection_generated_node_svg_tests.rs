use super::*;

#[test]
fn generated_pseudo_content_wraps_real_children_in_source_order() -> Result<(), String> {
    let document = HtmlDocument::parse(
        "<style>.target:before{content:'before'}.target:after{content:'after'}</style><div class=target>real</div>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let projected = find_element(&nodes, "div").ok_or("projected div was missing")?;
    let projected = html_node_children(projected).ok_or("projected div is not an element")?;
    let before = find_span_with_data_krr_pseudo(projected, "before")
        .ok_or("generated before pseudo node must exist")?;
    let after = find_span_with_data_krr_pseudo(projected, "after")
        .ok_or("generated after pseudo node must exist")?;
    assert_eq!(text(Some(before)), Some("before"));
    assert_eq!(text(Some(after)), Some("after"));
    assert_eq!(text(projected.first()), Some("before"));
    assert_eq!(text(projected.get(1)), Some("real"));
    assert_eq!(text(projected.get(2)), Some("after"));
    Ok(())
}

#[test]
fn generated_image_data_without_supported_svg_payload_falls_back_to_img_node() {
    for source in [
        "https://example.com/picture.png",
        "data:image/svg+xml",
        "data:image/svg+xml;base64,%%%",
    ] {
        let document = HtmlDocument::parse(&format!(
            "<style>.target:after{{content:url('{source}')}}</style><div class=target></div>"
        ));
        let nodes = document.interactive_nodes_with_styles(&HashMap::new());
        let image_attributes = find_element(&nodes, "div")
            .and_then(html_node_children)
            .and_then(|children| find_span_with_data_krr_pseudo(children, "after"))
            .and_then(html_node_children)
            .and_then(|children| find_element(children, "img"))
            .and_then(html_node_attributes);
        assert!(
            image_attributes.is_some_and(|attributes| {
                attributes
                    .iter()
                    .any(|(name, value)| name == "src" && value == source)
            }),
            "expected generated image to preserve source {source}"
        );
    }
}

pub(super) fn find_element<'a>(
    nodes: &'a [HtmlDocumentNode],
    tag: &str,
) -> Option<&'a HtmlDocumentNode> {
    nodes.iter().find_map(|node| match node {
        HtmlDocumentNode::Element {
            tag: candidate,
            children,
            ..
        } if candidate == tag => Some(node),
        HtmlDocumentNode::Element { children, .. } => find_element(children, tag),
        HtmlDocumentNode::Text(_) => None,
    })
}

fn html_node_children(node: &HtmlDocumentNode) -> Option<&Vec<HtmlDocumentNode>> {
    if let HtmlDocumentNode::Element { children, .. } = node {
        Some(children)
    } else {
        None
    }
}

fn html_node_attributes(node: &HtmlDocumentNode) -> Option<&Vec<(String, String)>> {
    if let HtmlDocumentNode::Element { attributes, .. } = node {
        Some(attributes)
    } else {
        None
    }
}

fn find_span_with_data_krr_pseudo<'a>(
    nodes: &'a [HtmlDocumentNode],
    pseudo: &str,
) -> Option<&'a HtmlDocumentNode> {
    nodes.iter().find(|node| {
        let HtmlDocumentNode::Element {
            tag, attributes, ..
        } = node
        else {
            return false;
        };
        if tag != "span" {
            return false;
        }

        attributes
            .iter()
            .any(|(name, value)| name == "data-krr-pseudo" && value == pseudo)
    })
}

pub(super) fn host_has_no_style_attribute(host: &HtmlDocumentNode) -> bool {
    html_node_attributes(host)
        .is_some_and(|attributes| attributes.iter().all(|(name, _)| name != "style"))
}

pub(super) fn host_has_generated_svg_after(host: &HtmlDocumentNode) -> bool {
    html_node_children(host)
        .and_then(|children| find_span_with_data_krr_pseudo(children, "after"))
        .is_some_and(generated_after_has_svg)
}

fn generated_after_has_svg(after: &HtmlDocumentNode) -> bool {
    let style_is_applied = html_node_attributes(after).is_some_and(|attributes| {
        attributes
            .iter()
            .any(|(name, value)| name == "style" && value.contains("width: 40px"))
    });
    let svg_is_embedded = html_node_children(after)
        .and_then(|children| find_element(children, "svg"))
        .and_then(html_node_attributes)
        .is_some_and(|attributes| {
            attributes.iter().any(|(name, value)| {
                name == EMBEDDED_SVG_MARKUP_ATTRIBUTE && value.contains("<svg")
            })
        });
    style_is_applied && svg_is_embedded
}

#[test]
fn helper_node_apis_return_none_for_non_elements() {
    let text = HtmlDocumentNode::Text("plain".to_string());
    let element = HtmlDocumentNode::Element {
        node_id: 1,
        tag: "div".to_string(),
        attributes: Vec::new(),
        children: Vec::new(),
    };

    assert!(html_node_children(&text).is_none());
    assert!(html_node_attributes(&text).is_none());
    assert!(find_span_with_data_krr_pseudo(std::slice::from_ref(&element), "before").is_none());
}
