use super::super::html_dom_helpers::collect_scripts;
use super::{HtmlDocument, HtmlDocumentScript};
#[path = "html_document_parse_source_order.rs"]
mod source_order;
#[path = "html_document_parse_tree.rs"]
mod tree;
use html5ever::{
    TokenizerResult,
    tokenizer::{BufferQueue, Tokenizer, TokenizerOpts},
};
use markup5ever_rcdom::RcDom;
use source_order::{ParsedSourceOrder, SourceOrderSink};
use std::collections::HashMap;

impl HtmlDocument {
    pub(crate) fn parse(source: &str) -> Self {
        let ParsedSourceOrder {
            document: parsed,
            body_onload_script_index,
            body_onload_source,
            body_onload_source_order_index,
            source_order,
            later_body_onload_tokens,
        } = parse_with_source_order(source);
        let mut document = Self {
            document: parsed.document,
            body_onload_script_index,
            body_onload_source,
            source_order,
            body_onload_source_order_index,
            later_body_onload_tokens,
            nodes: HashMap::new(),
            node_ids: HashMap::new(),
            textarea_values: Default::default(),
            select_value_empty_overrides: Default::default(),
            next_node_id: 1,
            tree_revision: 0,
            interactive_rules: Default::default(),
            prevalidated_image_events: HashMap::new(),
        };
        document.register_subtree(&document.document.clone());
        document
    }

    pub(crate) fn render(&self) -> String {
        super::super::html_snapshot::render_document(&self.document)
    }

    pub(crate) fn inline_scripts(&self) -> Result<Vec<HtmlDocumentScript>, String> {
        let mut scripts = Vec::new();
        collect_scripts(&self.document, &mut scripts)?;
        Ok(self.append_later_body_onload_scripts(scripts))
    }

    /// body または frameset の onload 属性へ到達する前に実行される inline script 数を返す。
    ///
    /// body.onload と frameset.onload は Window の load プロパティと共有するため、V8 の初期化時点では
    /// なく、HTML パーサが対応する開始タグを処理する順序で導入しなければならない。
    pub(crate) fn body_onload_script_index(&self) -> Option<usize> {
        self.body_onload_script_index
    }

    pub(crate) fn body_onload_source(&self) -> Option<&str> {
        self.body_onload_source.as_deref()
    }

    fn append_later_body_onload_scripts(&self, scripts: Vec<String>) -> Vec<HtmlDocumentScript> {
        let mut ordered = Vec::with_capacity(scripts.len() + self.later_body_onload_tokens.len());
        let mut tokens = self.later_body_onload_tokens.iter().peekable();
        for (index, script) in scripts
            .into_iter()
            .map(Some)
            .chain(std::iter::once(None))
            .enumerate()
        {
            while let Some(token) = tokens.next_if(|token| token.script_index == index) {
                ordered.push(HtmlDocumentScript::LaterBodyOnload(token.source.clone()));
            }
            if let Some(script) = script {
                ordered.push(HtmlDocumentScript::Source(script));
            }
        }
        ordered
    }
}

fn parse_with_source_order(source: &str) -> ParsedSourceOrder {
    let sink = SourceOrderSink::new(RcDom::default());
    let tokenizer = Tokenizer::new(sink, TokenizerOpts::default());
    let input = BufferQueue::default();
    input.push_back(source.to_string().into());
    loop {
        if matches!(tokenizer.feed(&input), TokenizerResult::Done) {
            break;
        }
    }
    tokenizer.end();
    tokenizer.sink.finish()
}

#[cfg(test)]
#[path = "html_document_parse_tests.rs"]
mod tests;
