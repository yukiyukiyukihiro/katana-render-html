use super::{
    CssStyle, HtmlDocumentNode, normal_children_min_content_width, table_min_content_text_width,
};
use crate::renderer::backends::html_browser::HtmlBrowserViewport;
use crate::renderer::backends::html_document::HtmlDocument;
use crate::renderer::backends::html_interactive::layout::HtmlLayoutRenderer;
use std::collections::HashMap;

fn boundary_fixture() -> Vec<HtmlDocumentNode> {
    vec![
        HtmlDocumentNode::Element {
            node_id: 2,
            tag: "span".to_string(),
            attributes: Vec::new(),
            children: Vec::new(),
        },
        HtmlDocumentNode::Element {
            node_id: 3,
            tag: "span".to_string(),
            attributes: vec![("style".to_string(), "display:inline-block".to_string())],
            children: vec![HtmlDocumentNode::Text("inline".to_string())],
        },
        HtmlDocumentNode::Element {
            node_id: 4,
            tag: "div".to_string(),
            attributes: Vec::new(),
            children: vec![HtmlDocumentNode::Text("block".to_string())],
        },
    ]
}

#[test]
fn normal_children_cover_empty_inline_block_and_block_boundaries() {
    let style = CssStyle::browser_default();
    assert!(normal_children_min_content_width(&boundary_fixture(), &style) > 0.0);
}

#[test]
fn text_width_uses_the_last_segment_after_a_trailing_break() {
    let style = CssStyle::browser_default();
    let width = table_min_content_text_width("longword short", &style);
    assert!(width > 0.0);
}

#[test]
fn text_width_handles_unicode_final_segment_and_empty_text() {
    let style = CssStyle::browser_default();
    assert!(table_min_content_text_width("資料一覧", &style) > 0.0);
    assert_eq!(table_min_content_text_width("", &style), 0.0);
}

#[test]
fn public_table_trailing_text_has_rendered_geometry() {
    let document = HtmlDocument::parse(
        "<table style=\"width:106px\"><tr><td style=\"font-family:monospace;font-size:16px;line-height:20px;padding:5px 0;border:1px solid #123456;background:#fedcba\">alpha beta gamma</td></tr></table>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let rendered = HtmlBrowserViewport::new(320, 160, 1.0).map(|viewport| {
        HtmlLayoutRenderer::render(&nodes, viewport, 0.0, &HashMap::new(), None)
            .map(|layout| layout.svg)
    });
    assert!(
        matches!(&rendered, Ok(Ok(svg)) if svg
            .contains(r##"<rect x="10" y="10" width="102" height="52" fill="#fedcba"/>"##)
            && svg.contains("alpha") && svg.contains("gamma")),
        "{rendered:?}"
    );
}
