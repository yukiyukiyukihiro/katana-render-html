use super::{
    CssStyle, Display, HtmlDocumentNode, intrinsic_layout_width, intrinsic_styled_node_width,
    intrinsic_text_width, measured_text_width, min_content_text_width, vertical,
};

#[test]
fn descendant_max_width_limits_parent_intrinsic_size() {
    let node = element(
        "div",
        "",
        vec![element(
            "p",
            "max-width:40px",
            vec![HtmlDocumentNode::Text(
                "A long description that must wrap".to_string(),
            )],
        )],
    );
    assert_eq!(
        intrinsic_layout_width(&node, &CssStyle::browser_default(), 400.0),
        40.0
    );
}

#[test]
fn anonymous_text_intrinsic_width_collapses_html_whitespace() {
    let style = CssStyle::browser_default();
    let node = HtmlDocumentNode::Text("\n  Section\t title\n".to_string());

    assert_eq!(
        intrinsic_text_width(&node, &style),
        measured_text_width("Section title", &style)
    );
}

#[test]
fn inline_text_intrinsic_width_preserves_collapsed_boundary_spaces() {
    let style = CssStyle::browser_default();
    let node = element("span", "", vec![HtmlDocumentNode::Text(" / ".to_string())]);

    assert_eq!(
        intrinsic_styled_node_width(&node, &style, 300.0),
        measured_text_width(" / ", &style)
    );
}

#[test]
fn inline_intrinsic_width_skips_hidden_and_flushes_block_children() {
    let node = element(
        "div",
        "",
        vec![
            element(
                "span",
                "display: none",
                vec![HtmlDocumentNode::Text("hidden".into())],
            ),
            HtmlDocumentNode::Text("inline".to_string()),
            element(
                "div",
                "",
                vec![HtmlDocumentNode::Text("block content".into())],
            ),
        ],
    );

    assert!(intrinsic_layout_width(&node, &CssStyle::browser_default(), 400.0) > 50.0);
}

#[test]
fn styled_image_uses_png_intrinsic_width() {
    let source = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB";
    let node = HtmlDocumentNode::Element {
        node_id: 1,
        tag: "img".to_string(),
        attributes: vec![("src".to_string(), source.to_string())],
        children: Vec::new(),
    };

    assert_eq!(
        intrinsic_styled_node_width(&node, &CssStyle::browser_default(), 100.0),
        1.0
    );
}

#[test]
fn flex_item_intrinsic_width_keeps_inline_badge_padding() {
    let tag = "span".to_string();
    let attributes = vec![(
        "style".to_string(),
        "display:inline-block;padding:4px 10px".to_string(),
    )];
    let children = vec![HtmlDocumentNode::Text("要件仕様 v1".to_string())];
    let mut badge_style = CssStyle::from_element(&tag, &attributes, &CssStyle::browser_default());
    badge_style.resolve_text_line_height(&children);
    let badge = HtmlDocumentNode::Element {
        node_id: 1,
        tag,
        attributes,
        children,
    };
    let text_width = measured_text_width("要件仕様 v1", &badge_style);

    assert!(intrinsic_layout_width(&badge, &badge_style, 300.0) >= text_width + 20.0);
}

#[path = "layout_intrinsic_width_nested_tests.rs"]
mod width_nested;
use width_nested::element;
