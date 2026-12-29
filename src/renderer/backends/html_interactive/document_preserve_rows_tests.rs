use super::*;

#[test]
fn structural_helpers_preserve_rows_text_and_empty_input_defaults() {
    assert_table_rows_preserve_cells();
    assert_input_defaults_are_seeded();
}

#[test]
fn explicit_breaks_survive_html_whitespace_collapse_and_text_wrapping() {
    let nodes = [element(
        "h1",
        vec![
            HtmlDocumentNode::Text(" First   line ".to_string()),
            element("br", Vec::new()),
            HtmlDocumentNode::Text(" Second   line ".to_string()),
        ],
    )];

    let text = node_text(&nodes);
    assert_eq!(text, "First line\nSecond line");
    assert_eq!(wrap_text(&text, 400.0, 16.0), ["First line", "Second line"]);
    assert_eq!(
        wrap_text("first\n\nthird", 400.0, 16.0),
        ["first", "", "third"]
    );
    assert_eq!(
        wrap_text("日本語の長い文章です", 44.0, 10.0),
        ["日本語の", "長い文章", "です"]
    );
    assert_eq!(
        wrap_text("日本語、句読点。", 44.0, 10.0),
        ["日本語、", "句読点。"]
    );
    assert_eq!(wrap_text("Summary text", 105.0, 16.0), ["Summary text"]);
    assert_eq!(text_capacity(105.0, 16.0, TEXT_CHARACTER_WIDTH_FACTOR), 12);
    assert_eq!(text_capacity(104.0, 16.0, TEXT_CHARACTER_WIDTH_FACTOR), 11);
}

#[test]
fn nowrap_suppresses_soft_wraps_but_preserves_explicit_breaks() {
    let mut style = CssStyle::browser_default();
    style.white_space = CssWhiteSpace::NoWrap;

    assert_eq!(
        wrap_text_with_style("first second", 1.0, &style),
        ["first second"]
    );
    assert_eq!(
        wrap_text_with_style("first\nsecond", 1.0, &style),
        ["first", "second"]
    );
    assert_eq!(wrap_text_with_style("\n", 1.0, &style), [""]);
    assert_eq!(wrap_text_with_style("first\n", 1.0, &style), ["first"]);
    assert_eq!(wrap_text_with_style("\n\n", 1.0, &style), ["", ""]);
    assert_eq!(
        wrap_text_with_style("first\u{00a0} \t", 1.0, &style),
        ["first\u{00a0}"]
    );
}

fn assert_table_rows_preserve_cells() {
    let rows = table_rows(&[
        HtmlDocumentNode::Text("ignored".to_string()),
        table_fixture(),
    ]);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].len(), 2);
    assert_eq!(rows[0][0].tag, "th");
    assert!(rows[0][0].attributes.is_empty());
    assert_eq!(
        node_text(&[element(
            "span",
            vec![HtmlDocumentNode::Text("Ready".to_string())],
        )]),
        "Ready"
    );
}

fn table_fixture() -> HtmlDocumentNode {
    element(
        "table",
        vec![
            HtmlDocumentNode::Text("ignored table text".to_string()),
            element(
                "tbody",
                vec![element(
                    "tr",
                    vec![
                        HtmlDocumentNode::Text("ignored row text".to_string()),
                        element("th", vec![HtmlDocumentNode::Text("Feature".to_string())]),
                        element("td", vec![HtmlDocumentNode::Text("Ready".to_string())]),
                    ],
                )],
            ),
        ],
    )
}

fn assert_input_defaults_are_seeded() {
    let inputs = vec![element(
        "section",
        vec![
            element_with_id(1, "input", Vec::new()),
            element_with_id(2, "textarea", Vec::new()),
            element("p", vec![HtmlDocumentNode::Text("plain".to_string())]),
        ],
    )];
    let mut values = HashMap::new();
    assert!(seed_input_values(&inputs, &mut values, &|_| Ok(String::new())).is_ok());
    assert_eq!(values.len(), 2);
    assert!(values.values().all(String::is_empty));
    assert!(is_input_tag("textarea"));
    assert_eq!(input_initial_value(&[]), "");
}

fn element(tag: &str, children: Vec<HtmlDocumentNode>) -> HtmlDocumentNode {
    element_with_id(0, tag, children)
}

fn element_with_id(node_id: u64, tag: &str, children: Vec<HtmlDocumentNode>) -> HtmlDocumentNode {
    HtmlDocumentNode::Element {
        node_id,
        tag: tag.to_string(),
        attributes: Vec::new(),
        children,
    }
}
