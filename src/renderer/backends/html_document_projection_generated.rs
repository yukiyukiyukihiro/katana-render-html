use super::super::super::html_css::{
    CssGeneratedContent, CssPseudoRequest, CssPseudoStyle, HtmlAttributes,
};
use super::super::super::html_css_selector::{CssAncestor, CssPseudoElement};
use super::super::{HtmlDocument, HtmlDocumentNode};
use super::InteractiveElementProjection;
use base64::Engine as _;
use percent_encoding::percent_decode_str;
use std::collections::{HashMap, HashSet};

const GENERATED_NODE_FLAG: u64 = 1 << 63;
const GENERATED_NODE_SHIFT: u32 = 3;
const GENERATED_HOST_MASK: u64 = (1 << (63 - GENERATED_NODE_SHIFT)) - 1;
const BEFORE_NODE_SLOT: u64 = 1;
const AFTER_NODE_SLOT: u64 = 3;
const GENERATED_CONTENT_NODE_OFFSET: u64 = 1;
const GENERATED_SVG_VIEWPORT_WIDTH: f32 = 1024.0;

struct ProjectedSvg {
    tag: String,
    attributes: HtmlAttributes,
    children: Vec<HtmlDocumentNode>,
}

impl InteractiveElementProjection<'_> {
    pub(super) fn pseudo_node(
        &self,
        host_node_id: u64,
        pseudo_element: CssPseudoElement,
        hovered: bool,
        focused: bool,
        focus_visible: bool,
        inheritance_ancestors: &[CssAncestor],
    ) -> Option<HtmlDocumentNode> {
        let (attributes, content) = self.resolve_pseudo_style(
            pseudo_element,
            hovered,
            focused,
            focus_visible,
            inheritance_ancestors,
        )?;
        let slot = self.pseudo_slot(pseudo_element);
        Some(projected_pseudo_node(
            host_node_id,
            slot,
            pseudo_element,
            attributes,
            content,
        ))
    }

    fn resolve_pseudo_style(
        &self,
        pseudo_element: CssPseudoElement,
        hovered: bool,
        focused: bool,
        focus_visible: bool,
        inheritance_ancestors: &[CssAncestor],
    ) -> Option<(HtmlAttributes, CssGeneratedContent)> {
        let CssPseudoStyle {
            attributes,
            content,
        } = self.css.pseudo_style_at_state(CssPseudoRequest {
            tag: &self.tag,
            attributes: &self.source_attributes,
            ancestors: self.ancestors,
            inheritance_ancestors,
            sibling_index: self.sibling_index,
            sibling_type_index: self.sibling_type_index,
            sibling_type_count: self.sibling_type_count,
            hovered,
            focused,
            focus_visible,
            pseudo_element,
        })?;
        Some((attributes, content))
    }

    fn pseudo_slot(&self, pseudo_element: CssPseudoElement) -> u64 {
        match pseudo_element {
            CssPseudoElement::Before => BEFORE_NODE_SLOT,
            CssPseudoElement::After => AFTER_NODE_SLOT,
        }
    }
}

fn projected_pseudo_node(
    host_node_id: u64,
    slot: u64,
    pseudo_element: CssPseudoElement,
    mut attributes: HtmlAttributes,
    content: CssGeneratedContent,
) -> HtmlDocumentNode {
    let pseudo_name = match pseudo_element {
        CssPseudoElement::Before => "before",
        CssPseudoElement::After => "after",
    };
    attributes.push(("data-krr-pseudo".to_string(), pseudo_name.to_string()));
    let children = match content {
        CssGeneratedContent::Text(text) => vec![HtmlDocumentNode::Text(text)],
        CssGeneratedContent::Image(source) => vec![generated_image_node(
            host_node_id,
            slot + GENERATED_CONTENT_NODE_OFFSET,
            source,
        )],
    };
    HtmlDocumentNode::Element {
        node_id: generated_node_id(host_node_id, slot),
        tag: "span".to_string(),
        attributes,
        children,
    }
}

fn generated_node_id(host_node_id: u64, slot: u64) -> u64 {
    GENERATED_NODE_FLAG | ((host_node_id & GENERATED_HOST_MASK) << GENERATED_NODE_SHIFT) | slot
}

fn generated_image_node(host_node_id: u64, slot: u64, source: String) -> HtmlDocumentNode {
    decoded_svg_data(&source)
        .and_then(project_data_svg)
        .map(|svg| HtmlDocumentNode::Element {
            node_id: generated_node_id(host_node_id, slot),
            tag: svg.tag,
            attributes: svg.attributes,
            children: svg.children,
        })
        .unwrap_or_else(|| fallback_image_node(host_node_id, slot, source))
}

fn project_data_svg(svg: String) -> Option<ProjectedSvg> {
    let document = HtmlDocument::parse(&svg);
    document
        .interactive_nodes_with_styles_at_width_and_hover(
            &HashMap::new(),
            GENERATED_SVG_VIEWPORT_WIDTH,
            &HashSet::new(),
        )
        .into_iter()
        .find_map(take_embedded_svg)
}

fn fallback_image_node(host_node_id: u64, slot: u64, source: String) -> HtmlDocumentNode {
    HtmlDocumentNode::Element {
        node_id: generated_node_id(host_node_id, slot),
        tag: "img".to_string(),
        attributes: vec![("src".to_string(), source)],
        children: Vec::new(),
    }
}

fn take_embedded_svg(node: HtmlDocumentNode) -> Option<ProjectedSvg> {
    match node {
        HtmlDocumentNode::Element {
            tag,
            attributes,
            children,
            ..
        } if tag == "svg" => Some(ProjectedSvg {
            tag,
            attributes,
            children,
        }),
        HtmlDocumentNode::Element { children, .. } => {
            children.into_iter().find_map(take_embedded_svg)
        }
        HtmlDocumentNode::Text(_) => None,
    }
}

fn decoded_svg_data(source: &str) -> Option<String> {
    let data = source.strip_prefix("data:image/svg+xml")?;
    let (metadata, payload) = data.split_once(',')?;
    let bytes = if metadata
        .split(';')
        .any(|part| part.eq_ignore_ascii_case("base64"))
    {
        base64::engine::general_purpose::STANDARD
            .decode(payload)
            .ok()?
    } else {
        percent_decode_str(payload).collect()
    };
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
#[path = "html_document_projection_generated_tests.rs"]
mod tests;
