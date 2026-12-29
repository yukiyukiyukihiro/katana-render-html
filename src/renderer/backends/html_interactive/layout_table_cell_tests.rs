use super::*;
use crate::renderer::backends::html_document::HtmlDocumentNode;

fn bordered_cell(row_border: &str, cell_border: &str) -> TableCell {
    TableCell {
        tag: "td".to_string(),
        attributes: vec![(
            "style".to_string(),
            format!("line-height:18px;padding:0;{cell_border}"),
        )],
        row_attributes: vec![("style".to_string(), row_border.to_string())],
        row_group_tag: None,
        row_group_attributes: Vec::new(),
        element_ids: None,
        children: vec![HtmlDocumentNode::Text("row".to_string())],
    }
}

#[test]
fn separated_cell_counts_both_horizontal_borders() {
    let cell = bordered_cell(
        "",
        "border-top:2px solid black;border-bottom:4px solid black",
    );
    assert_eq!(
        table_cell_height(&cell, 0, 200.0, &CssStyle::browser_default(), 0.0),
        24.0
    );
}

#[test]
fn collapsed_row_border_keeps_its_style_when_the_cell_has_no_border() {
    let cell = bordered_cell(
        "border-top:2px dashed blue;border-bottom:2px dashed blue",
        "",
    );
    let mut table = CssStyle::browser_default();
    table.border_collapse = true;
    let style = table_cell_style(&cell, 0, &table);
    assert_eq!(style.border_top_width(), 2.0);
    assert_eq!(style.border_bottom_width(), 2.0);
    assert_eq!(
        style.border_bottom_style,
        Some(crate::renderer::backends::html_interactive::style::CssBorderStyle::Dashed)
    );
    assert_eq!(table_cell_height(&cell, 0, 200.0, &table, 0.0), 20.0);
}

#[test]
fn collapsed_row_border_participates_in_cell_conflict_resolution() {
    let cell = bordered_cell(
        "border-top:2px solid red;border-bottom:1px solid blue",
        "border-top:3px solid black;border-bottom-style:solid",
    );
    let mut table = CssStyle::browser_default();
    table.border_collapse = true;
    let style = table_cell_style(&cell, 1, &table);
    assert_eq!(style.border_top_width(), 3.0);
    assert_eq!(style.border_top_color(), Some("black"));
    assert_eq!(style.border_bottom_width(), 1.0);
    assert_eq!(style.border_bottom_color(), Some("blue"));
    assert_eq!(table_cell_height(&cell, 1, 200.0, &table, 0.0), 20.0);
}

#[test]
fn legacy_table_border_reaches_cells_without_cell_css() {
    let cell = bordered_cell("", "");
    let mut table = CssStyle::browser_default();
    table.border_collapse = true;
    table.legacy_table_border = true;
    table.apply("border", "1px solid");
    let style = table_cell_style(&cell, 0, &table);
    assert_eq!(style.border_top_width(), 1.0);
    assert_eq!(style.border_right_width(), 1.0);
    assert_eq!(style.border_bottom_width(), 1.0);
    assert_eq!(style.border_left_width(), 1.0);
    assert_eq!(style.border.as_deref(), Some("#000000"));
}

#[test]
fn measured_text_preserves_nbsp_for_text_only_cells() {
    let cell = TableCell {
        tag: "td".to_string(),
        attributes: Vec::new(),
        row_attributes: Vec::new(),
        row_group_tag: None,
        row_group_attributes: Vec::new(),
        element_ids: None,
        children: vec![HtmlDocumentNode::Text("A\u{a0}B".to_string())],
    };
    assert_eq!(measured_cell_text(&cell), "A\u{a0}B");
}

#[test]
fn measured_text_falls_back_for_mixed_children_and_br() {
    let cell = TableCell {
        tag: "td".to_string(),
        attributes: Vec::new(),
        row_attributes: Vec::new(),
        row_group_tag: None,
        row_group_attributes: Vec::new(),
        element_ids: None,
        children: vec![
            HtmlDocumentNode::Text("A".to_string()),
            HtmlDocumentNode::Element {
                node_id: 1,
                tag: "span".to_string(),
                attributes: Vec::new(),
                children: vec![HtmlDocumentNode::Text("B".to_string())],
            },
            HtmlDocumentNode::Element {
                node_id: 2,
                tag: "br".to_string(),
                attributes: Vec::new(),
                children: Vec::new(),
            },
            HtmlDocumentNode::Text("C".to_string()),
        ],
    };
    assert_eq!(measured_cell_text(&cell), "AB\nC");
}
