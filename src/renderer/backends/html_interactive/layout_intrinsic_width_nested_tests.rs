use super::*;

pub(super) fn element(tag: &str, style: &str, children: Vec<HtmlDocumentNode>) -> HtmlDocumentNode {
    HtmlDocumentNode::Element {
        node_id: 1,
        tag: tag.to_string(),
        attributes: vec![("style".to_string(), style.to_string())],
        children,
    }
}

#[test]
fn flex_column_intrinsic_width_uses_widest_child() {
    let node = element(
        "div",
        "",
        vec![
            HtmlDocumentNode::Text("short".to_string()),
            HtmlDocumentNode::Text("considerably wider".to_string()),
        ],
    );
    let mut style = CssStyle::browser_default();
    style.display = Display::Flex;
    style.flex_direction = taffy::style::FlexDirection::Column;

    assert!(intrinsic_layout_width(&node, &style, 400.0) > 100.0);
}

#[test]
fn nowrap_nested_inline_intrinsic_width_uses_widest_explicit_line() {
    let text = "external\u{00a0}threat\u{00a0}10";
    let span_style = "display:inline-block;white-space:nowrap;font-size:15px";
    let nested = element(
        "div",
        "font-size:0",
        vec![element(
            "span",
            span_style,
            vec![
                HtmlDocumentNode::Text("first".to_string()),
                element("br", "", Vec::new()),
                HtmlDocumentNode::Text(text.to_string()),
            ],
        )],
    );
    let style = CssStyle::from_element(
        "span",
        &[("style".to_string(), span_style.to_string())],
        &CssStyle::browser_default(),
    );
    assert_eq!(
        intrinsic_layout_width(&nested, &CssStyle::browser_default(), 400.0),
        measured_text_width(text, &style)
    );
}

#[test]
fn element_min_content_width_recurses_through_children() {
    let node = element(
        "span",
        "padding: 2px",
        vec![HtmlDocumentNode::Text("longest-word".to_string())],
    );

    let style = CssStyle::browser_default();
    let expected = measured_text_width("longest-", &style).max(measured_text_width("word", &style));
    assert_eq!(min_content_text_width(&node, &style), expected);
}

#[test]
fn nowrap_min_content_keeps_nested_inline_run_together() {
    let style = CssStyle::from_attributes(
        &[(
            "style".to_string(),
            "white-space:nowrap;font-size:15px".to_string(),
        )],
        &CssStyle::browser_default(),
    );
    let node = element(
        "span",
        "white-space:nowrap;font-size:15px",
        vec![
            HtmlDocumentNode::Text("- external ".to_string()),
            element(
                "span",
                "",
                vec![HtmlDocumentNode::Text("threat".to_string())],
            ),
            HtmlDocumentNode::Text(" 10".to_string()),
        ],
    );
    assert_eq!(
        min_content_text_width(&node, &style),
        intrinsic_layout_width(&node, &style, style.viewport_width)
    );
}

#[test]
fn vertical_intrinsic_width_propagates_nested_wrapper_height() {
    let style = CssStyle::from_element(
        "div",
        &[("style".to_string(), "writing-mode:vertical-rl".to_string())],
        &CssStyle::browser_default(),
    );
    let children = vec![element(
        "div",
        "display:inline-block;height:190px",
        vec![element(
            "p",
            "",
            vec![HtmlDocumentNode::Text("wrapped text".into())],
        )],
    )];
    let expected = vertical::plan_width_for_test(&children, &style, 190.0);
    assert_eq!(
        vertical::vertical_plan_width(&children, &style),
        Some(expected)
    );
}

#[test]
fn vertical_automatic_width_uses_height_constrained_nested_block_content() {
    let parent = CssStyle::from_element(
        "div",
        &[(
            "style".into(),
            "display:flex;writing-mode:vertical-rl;width:158px;height:200px".into(),
        )],
        &CssStyle::browser_default(),
    );
    let declaration = "box-sizing:border-box;font-size:0;text-align:left;max-height:200px;overflow:hidden;color:#ffffff";
    let children=vec![element("div", "display:inline-block;font-size:12px;font-family:Helvetica;line-height:1.2;white-space:normal;word-wrap:normal",vec![element("h1","",vec![HtmlDocumentNode::Text("Vertical - Right to Left".into())]),element("p","",vec![HtmlDocumentNode::Text("五月のしまいの日曜でした。わたくしは賑にぎやかな市の教会の鐘の音で眼をさましました。もう日はよほど登って、まわりはみんなきらきらしていました。時計を見るとちょうど六時でした。".into())])])];
    let style = CssStyle::from_element("div", &[("style".into(), declaration.into())], &parent);
    let planned = vertical::vertical_plan_width(&children, &style);
    assert!(
        planned.is_some_and(|value| (160.0..220.0).contains(&value)),
        "planned {planned:?}"
    );
    let node = element("div", declaration, children);
    assert_eq!(Some(intrinsic_layout_width(&node, &style, 158.0)), planned);
}
