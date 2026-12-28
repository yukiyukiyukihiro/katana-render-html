use super::*;
use html5ever::{local_name, parse_document, tendril::TendrilSink, tokenizer::TagKind};

#[test]
fn iframe_start_without_a_tree_node_does_not_emit_source_order_entry() {
    let sink = SourceOrderSink::new(RcDom::default());
    sink.observe_source_order(&Tag {
        kind: TagKind::StartTag,
        name: local_name!(iframe),
        self_closing: false,
        attrs: Vec::new(),
        had_duplicate_attributes: false,
    });

    assert!(sink.finish().source_order.is_empty());
}

#[test]
fn iframe_token_in_select_is_skipped_when_collected_iframe_is_outside_select() {
    let document = parse_document(RcDom::default(), Default::default()).one("<iframe></iframe>");
    let visibility = RefCell::new(HashMap::new());

    let (_, source_order) = events::finish_source_order(
        &document,
        vec![events::SourceOrderEntry::Iframe { in_select: true }],
        None,
        None,
        &visibility,
        &mut [],
    );

    assert!(source_order.is_empty());
}
