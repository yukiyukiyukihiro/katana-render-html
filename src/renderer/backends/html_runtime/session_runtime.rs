use crate::private_v8 as v8;
#[cfg(test)]
use crate::renderer::backends::html_browser::HtmlBrowserSource;
#[cfg(test)]
use crate::renderer::backends::html_debug_trace::HtmlDebugTrace;
use crate::renderer::backends::html_document::{HtmlDocument, HtmlDocumentScript};
use crate::renderer::backends::html_runtime::dom_state::HtmlDomBridgeState;
use crate::renderer::backends::html_runtime::types::HtmlRuntimeError;
use katana_js_runtime::JsRuntime;
use markup5ever_rcdom::{Handle, NodeData};
use std::collections::HashMap;

use super::{StaticHtmlRuntime, StaticHtmlRuntimeSession};

impl StaticHtmlRuntime {
    pub(crate) fn render(&self, source: &str) -> Result<String, HtmlRuntimeError> {
        let document = HtmlDocument::parse(source);
        let scripts = document
            .inline_scripts()
            .map_err(HtmlRuntimeError::ExternalScript)?;
        if !Self::requires_runtime(&document, &scripts) {
            return Ok(document.render());
        }
        self.start_document(document)?.snapshot()
    }

    fn requires_runtime(document: &HtmlDocument, scripts: &[HtmlDocumentScript]) -> bool {
        !scripts.is_empty() || contains_lifecycle_handler(&document.document)
    }

    fn start_document(
        &self,
        document: HtmlDocument,
    ) -> Result<StaticHtmlRuntimeSession, HtmlRuntimeError> {
        let scripts = document
            .inline_scripts()
            .map_err(HtmlRuntimeError::ExternalScript)?;
        let body_onload_script_index = document.body_onload_script_index();
        let body_onload_source = document.body_onload_source().map(str::to_owned);

        JsRuntime::initialize();
        let mut isolate = v8::Isolate::new(Default::default());
        isolate.set_slot(HtmlDomBridgeState::new(document));

        let context = Self::execute_inline_scripts(
            &mut isolate,
            &scripts,
            body_onload_script_index,
            body_onload_source.as_deref(),
            "about:blank",
        )?;
        Ok(StaticHtmlRuntimeSession::scripted(
            context,
            isolate,
            HashMap::new(),
        ))
    }

    #[cfg(test)]
    pub(in crate::renderer::backends) fn start_interactive(
        &self,
        source: &HtmlBrowserSource,
    ) -> Result<StaticHtmlRuntimeSession, HtmlRuntimeError> {
        self.start_interactive_traced(source, &HtmlDebugTrace::disabled())
    }
}

fn contains_lifecycle_handler(node: &Handle) -> bool {
    if let NodeData::Element { attrs, .. } = &node.data
        && attrs.borrow().iter().any(|attribute| {
            let name = attribute.name.local.as_str();
            name.eq_ignore_ascii_case("onerror")
                || name.eq_ignore_ascii_case("onload")
                || name.eq_ignore_ascii_case("onreadystatechange")
        })
    {
        return true;
    }
    node.children
        .borrow()
        .iter()
        .any(contains_lifecycle_handler)
}

#[cfg(test)]
#[path = "session_runtime_tests.rs"]
mod tests;
