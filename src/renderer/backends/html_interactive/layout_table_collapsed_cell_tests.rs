use super::*;

fn region_cell_and_style(declarations: &str) -> (TableCell, CssStyle) {
    let cell = TableCell {
        tag: "td".to_string(),
        attributes: vec![("style".to_string(), declarations.to_string())],
        row_attributes: Vec::new(),
        row_group_tag: None,
        row_group_attributes: Vec::new(),
        element_ids: None,
        children: vec![HtmlDocumentNode::Text("領域".to_string())],
    };
    let mut style = CssStyle::browser_default();
    style.font_size = REGION_FONT_SIZE;
    style.line_height = REGION_LINE_HEIGHT;
    (cell, style)
}

#[test]
fn collapsed_cell_paints_outside_half_borders_and_keeps_half_insets() {
    let mut style = CssStyle::from_attributes(
        &[("style".into(), "border:2px solid black;padding:0".into())],
        &CssStyle::browser_default(),
    );
    style.border_collapse = true;
    let layout = super::super::TableCellLayout {
        previous_bottom_border: 0.0,
        row_index: 0,
        x: 1.0,
        y: 1.0,
        width: 158.0,
        height: 42.0,
        style: &style,
    };
    assert_eq!(
        super::super::table_cell_paint_bounds(&layout, &style),
        (0.0, 0.0, 160.0, 44.0)
    );
    assert_eq!(super::super::table_cell_horizontal_inset(&style), 2.0);
    assert_eq!(
        super::super::table_cell_border_inset(style.border_top_width(), &style),
        1.0
    );
    style.border_collapse = false;
    assert_eq!(super::super::table_cell_horizontal_inset(&style), 4.0);
}

#[test]
fn collapsed_cell_text_includes_the_previous_rows_shared_border() {
    let mut style = CssStyle::from_attributes(
        &[(
            "style".into(),
            "border-bottom:1px solid black;padding:0".into(),
        )],
        &CssStyle::browser_default(),
    );
    style.border_collapse = true;
    assert_eq!(super::super::table_cell_top_inset(&style, 0.0), 0.0);
    assert_eq!(super::super::table_cell_top_inset(&style, 1.0), 0.5);
    assert_eq!(super::super::table_cell_top_inset(&style, 3.0), 1.5);
    style.border_collapse = false;
    assert_eq!(super::super::table_cell_top_inset(&style, 3.0), 0.0);
}

#[test]
fn collapsed_tables_do_not_add_separate_border_spacing() {
    let mut style = CssStyle::browser_default();
    assert_eq!(super::super::table_border_spacing(&style), 2.0);
    style.border_collapse = true;
    assert_eq!(super::super::table_border_spacing(&style), 0.0);
}

#[test]
fn table_cell_height_matches_browser_padding_and_line_height() {
    let (cell, style) = region_cell_and_style(
        "font-size:14px;line-height:1.6;padding:12px 10px;border:1px solid #dce5ed",
    );

    assert!((table_cell_height(&cell, 0, 300.0, &style, 0.0) - 48.390625).abs() < 0.001);
}

#[test]
fn collapsed_table_rows_use_half_shared_borders() {
    let (cell, mut style) = region_cell_and_style(
        "font-size:14px;line-height:1.6;padding:12px 10px;border-bottom:1px solid #dce5ed",
    );
    style.border_collapse = true;

    assert!((table_cell_height(&cell, 0, 300.0, &style, 0.0) - 46.890625).abs() < 0.001);
    assert!((table_cell_height(&cell, 1, 300.0, &style, 1.0) - 47.390625).abs() < 0.001);
}

#[test]
fn collapsed_rows_use_the_stronger_adjacent_border() {
    let (cell, mut style) = region_cell_and_style(
        "font-size:14px;line-height:1.6;padding:12px 10px;border-top:1px solid #dce5ed;border-bottom:1px solid #dce5ed",
    );
    style.border_collapse = true;

    assert!((table_cell_height(&cell, 1, 300.0, &style, 3.0) - 48.390625).abs() < 0.001);
}

#[test]
fn collapsed_table_includes_both_exterior_half_borders() {
    let (mut cell, _) = region_cell_and_style(
        "line-height:40px;padding:0;border-top:2px solid black;border-bottom:2px solid black",
    );
    cell.children = vec![HtmlDocumentNode::Text("A".to_string())];
    let row = vec![cell];
    let mut style = CssStyle::browser_default();
    style.border_collapse = true;
    let top =
        super::super::collapsed_outer_border(Some(&row), 0, &style, CssStyle::border_top_width);
    let bottom =
        super::super::collapsed_outer_border(Some(&row), 0, &style, CssStyle::border_bottom_width);
    assert_eq!(top, 1.0);
    assert_eq!(bottom, 1.0);
    assert_eq!(
        top + table_cell_height(&row[0], 0, 200.0, &style, 0.0) + bottom,
        44.0
    );
    style.border_collapse = false;
    assert_eq!(
        super::super::collapsed_outer_border(Some(&row), 0, &style, CssStyle::border_top_width),
        0.0
    );
}
