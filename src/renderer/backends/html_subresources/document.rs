use super::document_scripts::load_scripts;
use super::{HtmlDocumentResources, HtmlSubresourceLoader};
use crate::renderer::backends::html_document::HtmlDocument;
pub(super) use crate::renderer::backends::html_dom_helpers::text_content;
use html5ever::{Attribute, QualName};
use markup5ever_rcdom::{Handle, NodeData};
use std::collections::HashMap;

const PREVALIDATED_IMAGE_EVENT_ATTRIBUTE: &str = "data-krr-prevalidated-image-event";

pub(super) fn load_document_resources(
    loader: &HtmlSubresourceLoader,
    document: &mut HtmlDocument,
) -> HtmlDocumentResources {
    document.clear_prevalidated_image_events();
    super::iframe::inline_iframes(loader, document);
    let stylesheets = load_stylesheets(loader, &document.document);
    let (scripts, body_onload_script_index) = load_scripts(loader, document);
    let body_onload_source = document.body_onload_source().map(str::to_owned);
    let root = document.document.clone();
    inline_images(loader, document, &root);
    HtmlDocumentResources {
        stylesheets,
        scripts,
        body_onload_script_index,
        body_onload_source,
    }
}

fn load_stylesheets(loader: &HtmlSubresourceLoader, document: &Handle) -> HashMap<String, String> {
    let mut references = Vec::new();
    collect_stylesheet_references(document, &mut references);
    references
        .into_iter()
        .filter_map(|reference| load_text(loader, "stylesheet", reference))
        .collect()
}

fn collect_stylesheet_references(node: &Handle, references: &mut Vec<String>) {
    if is_stylesheet(node)
        && let Some(href) = attribute(node, "href")
    {
        references.push(href);
    }
    for child in node.children.borrow().iter() {
        collect_stylesheet_references(child, references);
    }
}

fn inline_images(loader: &HtmlSubresourceLoader, document: &mut HtmlDocument, node: &Handle) {
    if is_tag(node, "img") {
        remove_attribute(node, PREVALIDATED_IMAGE_EVENT_ATTRIBUTE);
        if let Some(source) = attribute(node, "src") {
            match loader.load_image_data_url(&source) {
                Ok(data_url) => {
                    set_attribute(node, "src", &data_url);
                    document.cache_prevalidated_image_event(data_url, "load");
                    set_or_append_attribute(node, PREVALIDATED_IMAGE_EVENT_ATTRIBUTE, "load");
                }
                Err(error) => {
                    log_subresource_failure(loader, "image", &source, &error);
                    document.cache_prevalidated_image_event(source, "error");
                    set_or_append_attribute(node, PREVALIDATED_IMAGE_EVENT_ATTRIBUTE, "error");
                }
            }
        }
    }
    let children = node.children.borrow().clone();
    for child in children {
        inline_images(loader, document, &child);
    }
}

pub(super) fn load_text(
    loader: &HtmlSubresourceLoader,
    resource_kind: &'static str,
    reference: String,
) -> Option<(String, String)> {
    match loader.load_text(&reference) {
        Ok(source) => Some((reference, source)),
        Err(error) => {
            log_subresource_failure(loader, resource_kind, &reference, &error);
            None
        }
    }
}

fn log_subresource_failure(
    loader: &HtmlSubresourceLoader,
    resource_kind: &'static str,
    reference: &str,
    error: &str,
) {
    let document_origin = loader.document_origin();
    tracing::warn!(
        layer = "KRR runtime",
        operation = "load_subresource",
        document = document_origin,
        resource_kind,
        resource = reference,
        error,
        "HTML subresource load failed; rendering continues"
    );
}

fn is_stylesheet(node: &Handle) -> bool {
    is_tag(node, "link")
        && attribute(node, "rel").is_some_and(|rel| {
            rel.split_ascii_whitespace()
                .any(|value| value.eq_ignore_ascii_case("stylesheet"))
        })
}

pub(super) fn is_tag(node: &Handle, expected: &str) -> bool {
    matches!(&node.data, NodeData::Element { name, .. } if name.local.as_str().eq_ignore_ascii_case(expected))
}

pub(super) fn attribute(node: &Handle, expected: &str) -> Option<String> {
    let NodeData::Element { attrs, .. } = &node.data else {
        return None;
    };
    attrs
        .borrow()
        .iter()
        .find(|attribute| attribute.name.local.as_str().eq_ignore_ascii_case(expected))
        .map(|attribute| attribute.value.to_string())
}

fn set_attribute(node: &Handle, expected: &str, value: &str) {
    let NodeData::Element { attrs, .. } = &node.data else {
        return;
    };
    if let Some(attribute) = attrs
        .borrow_mut()
        .iter_mut()
        .find(|attribute| attribute.name.local.as_str().eq_ignore_ascii_case(expected))
    {
        attribute.value = value.into();
    }
}

fn set_or_append_attribute(node: &Handle, expected: &str, value: &str) {
    let NodeData::Element { attrs, .. } = &node.data else {
        return;
    };
    let mut attrs = attrs.borrow_mut();
    if let Some(attribute) = attrs
        .iter_mut()
        .find(|attribute| attribute.name.local.as_str().eq_ignore_ascii_case(expected))
    {
        attribute.value = value.into();
        return;
    }
    attrs.push(Attribute {
        name: QualName::new(None, Default::default(), expected.into()),
        value: value.into(),
    });
}

fn remove_attribute(node: &Handle, expected: &str) {
    let NodeData::Element { attrs, .. } = &node.data else {
        return;
    };
    attrs
        .borrow_mut()
        .retain(|attribute| !attribute.name.local.as_str().eq_ignore_ascii_case(expected));
}

#[cfg(test)]
#[path = "document_tests.rs"]
mod tests;
