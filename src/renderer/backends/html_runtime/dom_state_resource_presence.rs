use crate::renderer::backends::html_document::HtmlDocument;
use crate::renderer::backends::html_runtime::types::DomValue;

pub(super) fn resource_presence(document: &HtmlDocument) -> Result<DomValue, String> {
    let (images, frames) = document.resource_element_presence();
    Ok(DomValue::String(format!(
        "{}:{}",
        images as u8, frames as u8
    )))
}
