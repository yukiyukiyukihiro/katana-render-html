use super::HtmlSubresourceLoader;
use super::document::{attribute, is_tag, load_text, text_content};
use crate::renderer::backends::html_document::{
    HtmlDocument, HtmlDocumentScript, LaterBodyOnloadToken,
};
use html5ever::ns;
use markup5ever_rcdom::{Handle, NodeData};

pub(super) fn load_scripts(
    loader: &HtmlSubresourceLoader,
    document: &HtmlDocument,
) -> (Vec<HtmlDocumentScript>, Option<usize>) {
    let mut collector = ScriptCollector::new(loader, document);
    collector.collect(&document.source_order);
    collector.finish()
}

struct ScriptCollector<'a> {
    loader: &'a HtmlSubresourceLoader,
    scripts: Vec<HtmlDocumentScript>,
    body_source_order_index: Option<usize>,
    source_order_index: usize,
    body_onload_script_index: Option<usize>,
    later_body_onload_tokens: &'a [LaterBodyOnloadToken],
    next_later_token: usize,
}

impl<'a> ScriptCollector<'a> {
    fn new(loader: &'a HtmlSubresourceLoader, document: &'a HtmlDocument) -> Self {
        Self {
            loader,
            scripts: Vec::new(),
            body_source_order_index: document.body_onload_source_order_index,
            source_order_index: 0,
            body_onload_script_index: None,
            later_body_onload_tokens: &document.later_body_onload_tokens,
            next_later_token: 0,
        }
    }

    fn collect(&mut self, source_order: &[Handle]) {
        self.record_body_onload_script_index();
        for node in source_order {
            if is_tag(node, "script") {
                self.collect_script(node, false);
            } else {
                /* WHY: source_order は Script と HTML Iframe の項目だけで構成される。 */
                self.collect_iframe(node);
            }
            self.source_order_index += 1;
            self.record_body_onload_script_index();
        }
    }

    fn collect_iframe(&mut self, node: &Handle) {
        for child in node.children.borrow().iter() {
            self.collect_inline_frame_node(child);
        }
    }

    fn collect_inline_frame_node(&mut self, node: &Handle) {
        if is_html_tag(node, "script") {
            if let Some(script) = load_script(self.loader, node) {
                self.scripts.push(HtmlDocumentScript::Source(script));
            }
            return;
        }
        for child in node.children.borrow().iter() {
            self.collect_inline_frame_node(child);
        }
    }

    fn collect_script(&mut self, node: &Handle, _inside_inline_frame: bool) {
        if let Some(script) = load_script(self.loader, node) {
            self.scripts.push(HtmlDocumentScript::Source(script));
        }
    }

    fn record_body_onload_script_index(&mut self) {
        if self.body_onload_script_index.is_none()
            && self.body_source_order_index == Some(self.source_order_index)
        {
            self.body_onload_script_index = Some(self.scripts.len());
        }
        while let Some(token) = self.later_body_onload_tokens.get(self.next_later_token)
            && token.source_order_index == self.source_order_index
        {
            self.scripts
                .push(HtmlDocumentScript::LaterBodyOnload(token.source.clone()));
            self.next_later_token += 1;
        }
    }

    fn finish(self) -> (Vec<HtmlDocumentScript>, Option<usize>) {
        (self.scripts, self.body_onload_script_index)
    }
}

fn is_html_tag(node: &Handle, expected: &str) -> bool {
    matches!(&node.data, NodeData::Element { name, .. }
        if name.ns == ns!(html) && is_tag(node, expected))
}

fn load_script(loader: &HtmlSubresourceLoader, node: &Handle) -> Option<String> {
    if !crate::renderer::backends::html_dom_helpers::script_is_executable(node) {
        return None;
    }
    attribute(node, "src")
        .map(|reference| load_text(loader, "script", reference).map(|(_, source)| source))
        .unwrap_or_else(|| Some(text_content(node)))
}

#[cfg(test)]
#[path = "document_scripts_tests.rs"]
mod tests;
