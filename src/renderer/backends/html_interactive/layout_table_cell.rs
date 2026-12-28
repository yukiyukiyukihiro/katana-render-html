use super::super::document::{TableCell, node_text, wrap_text_with_style};
use super::super::layout_text::collapsed_anonymous_text;
use super::super::style::{CssStyle, CssTextAlign};
use super::COLLAPSED_BORDER_SHARE;
use crate::renderer::backends::html_document::HtmlDocumentNode;

const TABLE_HEADER_FONT_WEIGHT: u16 = 700;

pub(super) fn table_cell_height(
    cell: &TableCell,
    row_index: usize,
    column_width: f32,
    inherited: &CssStyle,
    previous_bottom_border: f32,
) -> f32 {
    let style = table_cell_style(cell, row_index, inherited);
    let horizontal_inset = table_cell_horizontal_inset(&style);
    let vertical_inset = table_cell_vertical_inset(&style, row_index, previous_bottom_border);
    let content_height = wrap_text_with_style(
        &measured_cell_text(cell),
        (column_width - horizontal_inset).max(0.0),
        &style,
    )
    .len() as f32
        * style.line_height;
    content_height + vertical_inset
}

fn measured_cell_text(cell: &TableCell) -> String {
    let mut raw = String::new();
    for child in &cell.children {
        match child {
            HtmlDocumentNode::Text(value) => raw.push_str(value),
            HtmlDocumentNode::Element { .. } => return node_text(&cell.children),
        }
    }
    collapsed_anonymous_text(&raw)
}

pub(super) fn table_cell_horizontal_inset(style: &CssStyle) -> f32 {
    style.padding_left
        + style.padding_right
        + super::table_cell_border_inset(style.border_left_width(), style)
        + super::table_cell_border_inset(style.border_right_width(), style)
}

pub(super) fn table_cell_vertical_inset(
    style: &CssStyle,
    row_index: usize,
    previous_bottom_border: f32,
) -> f32 {
    let (top_border, bottom_border) = if style.border_collapse {
        let shared = previous_bottom_border.max(style.border_top_width()) * COLLAPSED_BORDER_SHARE;
        (
            if row_index == 0 {
                style.border_top_width() * COLLAPSED_BORDER_SHARE
            } else {
                shared
            },
            style.border_bottom_width() * COLLAPSED_BORDER_SHARE,
        )
    } else {
        (style.border_top_width(), style.border_bottom_width())
    };
    style.padding_top + style.padding_bottom + top_border + bottom_border
}

fn apply_header_style(style: &mut CssStyle, cell: &TableCell) {
    style.font_weight = style.font_weight.max(TABLE_HEADER_FONT_WEIGHT);
    let has_text_align = cell.attributes.iter().any(|(name, value)| {
        name.eq_ignore_ascii_case("align")
            || (name.eq_ignore_ascii_case("style")
                && value
                    .split(';')
                    .any(|declaration| declaration.trim_start().starts_with("text-align")))
    });
    if !has_text_align {
        style.text_align = CssTextAlign::Center;
    }
}

pub(super) fn table_cell_style(
    cell: &TableCell,
    row_index: usize,
    inherited: &CssStyle,
) -> CssStyle {
    table_cell_styles(cell, row_index, inherited).2
}

pub(super) fn table_cell_styles(
    cell: &TableCell,
    row_index: usize,
    inherited: &CssStyle,
) -> (Option<CssStyle>, CssStyle, CssStyle) {
    let is_header = row_index == 0 && cell.tag == "th";
    let (group_style, row_style) = table_row_styles(cell, inherited);
    let mut style = CssStyle::from_element(&cell.tag, &cell.attributes, &row_style);
    apply_default_cell_border(&mut style, inherited);
    style.border_collapse = inherited.border_collapse;
    apply_collapsed_row_borders(&mut style, &row_style);
    if is_header {
        apply_header_style(&mut style, cell);
    }
    style.resolve_text_line_height(&cell.children);
    apply_cell_colors(&mut style, &row_style, inherited);
    (group_style, row_style, style)
}

pub(super) fn table_row_styles(
    cell: &TableCell,
    inherited: &CssStyle,
) -> (Option<CssStyle>, CssStyle) {
    let group_style = cell
        .row_group_tag
        .as_deref()
        .map(|tag| CssStyle::from_element(tag, &cell.row_group_attributes, inherited));
    let group_inherited = group_style.as_ref().unwrap_or(inherited);
    let mut row_style = CssStyle::from_element("tr", &cell.row_attributes, group_inherited);
    if cell.row_group_tag.is_none() && cell.row_attributes.is_empty() {
        row_style.vertical_align = super::super::style::CssVerticalAlign::Middle;
    }
    (group_style, row_style)
}

fn apply_default_cell_border(style: &mut CssStyle, inherited: &CssStyle) {
    if style.has_border_edge_overrides() {
        return;
    }
    if inherited.legacy_table_border {
        /* WHY: HTML の border 属性は currentColor の境界線を全セルへ適用する。 */
        style.apply("border", &format!("1px solid {}", inherited.color));
    } else {
        style.border_width = 0.0;
    }
}

fn apply_cell_colors(style: &mut CssStyle, row: &CssStyle, inherited: &CssStyle) {
    if !style.explicit_background && row.explicit_background {
        style.background = row.background.clone();
    }
    if !style.explicit_background && !row.explicit_background && inherited.explicit_background {
        style.background = inherited.background.clone();
    }
}

fn apply_collapsed_row_borders(style: &mut CssStyle, row: &CssStyle) {
    if !style.border_collapse {
        return;
    }
    if row.border_top_width() > style.border_top_width() {
        style.border_top_width = Some(row.border_top_width());
        style.border_top_style = Some(row.border_top_style.unwrap_or(row.border_style));
        style.border_top_color = row.border_top_color().map(str::to_string);
    }
    if row.border_bottom_width() > style.border_bottom_width() {
        style.border_bottom_width = Some(row.border_bottom_width());
        style.border_bottom_style = Some(row.border_bottom_style.unwrap_or(row.border_style));
        style.border_bottom_color = row.border_bottom_color().map(str::to_string);
    }
}

#[cfg(test)]
#[path = "layout_table_cell_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "layout_table_cell_legacy_padding_tests.rs"]
mod legacy_padding_tests;
