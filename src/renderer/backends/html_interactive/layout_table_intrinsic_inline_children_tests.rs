const INLINE_NODE: u64 = 3;

use super::*;

#[test]
fn nowrap_text_is_shaped_as_one_inline_run() {
    let mut style = CssStyle::browser_default();
    style.white_space = super::super::CssWhiteSpace::NoWrap;
    let text = "確認中の事項を一覧に表示する。";
    let expected = table_no_wrap_text_width(text, &style);
    assert_eq!(table_no_wrap_text_width(text, &style), expected);
    assert_eq!(
        TableIntrinsic::min_content_width(&HtmlDocumentNode::Text(text.to_string()), &style),
        expected
    );
}

fn inline_children_fixture() -> HtmlDocumentNode {
    HtmlDocumentNode::Element {
        node_id: 1,
        tag: "td".to_string(),
        attributes: Vec::new(),
        children: vec![
            HtmlDocumentNode::Text("prefix ".to_string()),
            HtmlDocumentNode::Element {
                node_id: 2,
                tag: "strong".to_string(),
                attributes: Vec::new(),
                children: vec![HtmlDocumentNode::Text("important".to_string())],
            },
            HtmlDocumentNode::Text(" suffix".to_string()),
        ],
    }
}

fn unbroken_inline_children_fixture() -> HtmlDocumentNode {
    HtmlDocumentNode::Element {
        node_id: INLINE_NODE,
        tag: "td".to_string(),
        attributes: Vec::new(),
        children: vec![
            HtmlDocumentNode::Text("prefix".to_string()),
            HtmlDocumentNode::Element {
                node_id: 4,
                tag: "strong".to_string(),
                attributes: Vec::new(),
                children: vec![HtmlDocumentNode::Text("important".to_string())],
            },
            HtmlDocumentNode::Text("suffix".to_string()),
        ],
    }
}

#[test]
fn normal_inline_children_keep_adjacent_min_content_runs() {
    let style = CssStyle::browser_default();
    let node = inline_children_fixture();
    let width = TableIntrinsic::min_content_width(&node, &style);
    let strong_width = TableIntrinsic::min_content_width(
        &HtmlDocumentNode::Element {
            node_id: 2,
            tag: "strong".to_string(),
            attributes: Vec::new(),
            children: vec![HtmlDocumentNode::Text("important".to_string())],
        },
        &style,
    );
    let prefix_width =
        TableIntrinsic::min_content_width(&HtmlDocumentNode::Text("prefix ".to_string()), &style);
    assert!(width > 0.0);
    assert!(width >= strong_width.max(prefix_width));
    assert!(
        width < strong_width + prefix_width,
        "width={width}, strong={strong_width}, prefix={prefix_width}"
    );
}

#[test]
fn normal_inline_children_join_unbroken_styled_runs() {
    let style = CssStyle::browser_default();
    let width = TableIntrinsic::min_content_width(&unbroken_inline_children_fixture(), &style);
    let prefix =
        TableIntrinsic::min_content_width(&HtmlDocumentNode::Text("prefix".to_string()), &style);
    let suffix =
        TableIntrinsic::min_content_width(&HtmlDocumentNode::Text("suffix".to_string()), &style);
    assert!(width > prefix + suffix);
}

#[test]
fn inline_boundary_uses_trailing_segment_after_internal_break() {
    let style = CssStyle::browser_default();
    let node = HtmlDocumentNode::Element {
        node_id: 5,
        tag: "td".to_string(),
        attributes: Vec::new(),
        children: vec![
            HtmlDocumentNode::Text("reallylongword x".to_string()),
            HtmlDocumentNode::Element {
                node_id: 6,
                tag: "strong".to_string(),
                attributes: Vec::new(),
                children: vec![HtmlDocumentNode::Text("bar".to_string())],
            },
        ],
    };
    let width = TableIntrinsic::min_content_width(&node, &style);
    let text_width = TableIntrinsic::min_content_width(
        &HtmlDocumentNode::Text("reallylongword x".to_string()),
        &style,
    );
    let strong_width =
        TableIntrinsic::min_content_width(&HtmlDocumentNode::Text("bar".to_string()), &style);
    assert!(width < text_width + strong_width);
}

#[test]
fn empty_inline_text_does_not_break_a_styled_run() {
    let style = CssStyle::browser_default();
    let node = HtmlDocumentNode::Element {
        node_id: 7,
        tag: "td".to_string(),
        attributes: Vec::new(),
        children: vec![
            HtmlDocumentNode::Text("prefix".to_string()),
            HtmlDocumentNode::Text(String::new()),
            HtmlDocumentNode::Element {
                node_id: 8,
                tag: "strong".to_string(),
                attributes: Vec::new(),
                children: vec![HtmlDocumentNode::Text("bar".to_string())],
            },
        ],
    };
    let width = TableIntrinsic::min_content_width(&node, &style);
    let prefix =
        TableIntrinsic::min_content_width(&HtmlDocumentNode::Text("prefix".to_string()), &style);
    let strong =
        TableIntrinsic::min_content_width(&HtmlDocumentNode::Text("bar".to_string()), &style);
    assert!(width >= prefix + strong);
}
