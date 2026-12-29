use super::geometry::TableColumnWidths;
use super::{CssStyle, TableCell, table_cell_height, table_cell_style};
use crate::markdown::svg_rasterize::SvgRasterizeOps;
use crate::renderer::backends::html_document::HtmlDocumentNode;
use crate::renderer::backends::{HtmlBrowserViewport, StaticHtmlFragmentRenderer};

#[path = "layout_table_legacy_geometry_tests.rs"]
mod legacy_geometry_tests;

const REGION_FONT_SIZE: f32 = 14.0;
const REGION_LINE_HEIGHT: f32 = 22.4;

#[test]
fn table_cell_uses_cascade_style_before_browser_fallbacks() {
    let header = styled_header_cell();
    let style = table_cell_style(&header, 0, &CssStyle::browser_default());
    assert_explicit_cell_style(&style);
    let fallback = table_cell_style(&empty_header_cell(), 0, &CssStyle::browser_default());
    assert_eq!(fallback.background, None);
    assert_eq!(fallback.color, "#000000");
}

fn styled_header_cell() -> TableCell {
    TableCell {
        tag: "th".to_string(),
        attributes: vec![(
            "style".to_string(),
            "background:#dbeafe;color:#173f5f;border:2px solid #112233".to_string(),
        )],
        row_attributes: Vec::new(),
        row_group_tag: None,
        row_group_attributes: Vec::new(),
        element_ids: None,
        children: Vec::new(),
    }
}

fn empty_header_cell() -> TableCell {
    TableCell {
        tag: "th".to_string(),
        attributes: Vec::new(),
        row_attributes: Vec::new(),
        row_group_tag: None,
        row_group_attributes: Vec::new(),
        element_ids: None,
        children: Vec::new(),
    }
}

fn assert_explicit_cell_style(style: &CssStyle) {
    assert_eq!(style.background.as_deref(), Some("#dbeafe"));
    assert_eq!(style.color, "#173f5f");
    assert_eq!(style.border.as_deref(), Some("#112233"));
    assert_eq!(style.border_width, 2.0);
}

#[test]
fn table_column_widths_respect_declared_percentages_and_fill_remaining_space() {
    let row = vec![
        header_cell_with_width(Some("6%")),
        header_cell_with_width(Some("28%")),
        header_cell_with_width(None),
    ];
    let widths = TableColumnWidths::resolve(&[row], 3, 1_000.0, &CssStyle::browser_default());
    assert_eq!(widths, [60.0, 280.0, 660.0]);
}

fn header_cell_with_width(width: Option<&str>) -> TableCell {
    let attributes = width.map_or_else(Vec::new, |width| {
        vec![("style".to_string(), format!("width:{width}"))]
    });
    TableCell {
        tag: "th".to_string(),
        attributes,
        row_attributes: Vec::new(),
        row_group_tag: None,
        row_group_attributes: Vec::new(),
        element_ids: None,
        children: Vec::new(),
    }
}

#[test]
fn table_row_background_is_inherited_by_cells_without_an_override() {
    let row_attributes = vec![(
        "style".to_string(),
        "background:#eef2ff;color:#223355".to_string(),
    )];
    let cell = TableCell {
        tag: "td".to_string(),
        attributes: Vec::new(),
        row_attributes,
        row_group_tag: None,
        row_group_attributes: Vec::new(),
        element_ids: None,
        children: Vec::new(),
    };
    let style = table_cell_style(&cell, 1, &CssStyle::browser_default());
    assert_eq!(style.background.as_deref(), Some("#eef2ff"));
    assert_eq!(style.color, "#223355");
    let table = CssStyle::from_attributes(
        &[("style".to_string(), "background:#ffffff".to_string())],
        &CssStyle::browser_default(),
    );
    assert_eq!(
        table_cell_style(&cell, 1, &table).background.as_deref(),
        Some("#eef2ff")
    );
}

#[test]
fn table_background_inherits_without_synthesizing_user_agent_borders() {
    let cell = TableCell {
        tag: "td".to_string(),
        attributes: Vec::new(),
        row_attributes: Vec::new(),
        row_group_tag: None,
        row_group_attributes: Vec::new(),
        element_ids: None,
        children: Vec::new(),
    };
    let table = CssStyle::from_attributes(
        &[("style".to_string(), "background:#ffffff".to_string())],
        &CssStyle::browser_default(),
    );
    let style = table_cell_style(&cell, 1, &table);
    assert_eq!(style.background.as_deref(), Some("#ffffff"));
    assert_eq!(style.border, None);
    assert_eq!(style.border_width, 0.0);
}

#[test]
fn table_header_style_preserves_bold_weight_and_cell_attributes() {
    let header = TableCell {
        tag: "th".to_string(),
        attributes: vec![
            (
                "style".to_string(),
                "font-weight:700;vertical-align:top".to_string(),
            ),
            ("rowspan".to_string(), "2".to_string()),
            ("colspan".to_string(), "2".to_string()),
        ],
        row_attributes: Vec::new(),
        row_group_tag: None,
        row_group_attributes: Vec::new(),
        element_ids: None,
        children: Vec::new(),
    };
    let style = table_cell_style(&header, 0, &CssStyle::browser_default());

    assert_eq!(style.font_weight, 700);
    assert_eq!(header.attributes[1].1, "2");
    assert_eq!(header.attributes[2].1, "2");
}

#[path = "layout_table_collapsed_cell_tests.rs"]
mod collapsed_cell;
