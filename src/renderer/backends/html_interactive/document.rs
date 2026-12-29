#[cfg(test)]
use super::constants::MIN_LAYOUT_WIDTH;
#[cfg(test)]
use super::constants::TEXT_CHARACTER_WIDTH_FACTOR;
#[cfg(test)]
use super::style::{CssStyle, CssWhiteSpace};
#[cfg(test)]
use super::text_metrics::text_width;
use crate::renderer::backends::html_css_cascade::is_css_color;
use crate::renderer::backends::html_interactive::parse_layout_value;
#[cfg(test)]
use unicode_linebreak::linebreaks;
use unicode_width::UnicodeWidthStr;

#[path = "document_line_break.rs"]
mod line_break;
#[path = "document_text_wrap.rs"]
mod text_wrap;

pub(super) use line_break::css_auto_linebreak_ends;
#[cfg(test)]
use line_break::{is_css_letter, suppress_slash_letter_breaks};
#[cfg(test)]
use text_wrap::{TEXT_FIT_EPSILON, take_styled_line, wrap_text_with_initial_width};
pub(in crate::renderer::backends::html_interactive) use text_wrap::{
    WrappedLineBreak, WrappedTextLine, wrap_text_with_initial_width_metadata, wrap_text_with_style,
    wrap_text_with_style_metadata,
};

#[path = "document_nodes.rs"]
mod nodes;

#[cfg(test)]
pub(super) use nodes::TableElementIds;
#[cfg(test)]
use nodes::is_input_tag;
pub(super) use nodes::{
    TableCell, TableGrid, TablePlacement, attribute, input_initial_value, node_text,
    seed_input_values, table_rows,
};

#[cfg(test)]
pub(super) fn wrap_text(text: &str, width: f32, font_size: f32) -> Vec<String> {
    wrap_text_with_factor(text, width, font_size, TEXT_CHARACTER_WIDTH_FACTOR)
}

#[cfg(test)]
pub(super) fn wrap_text_with_factor(
    text: &str,
    width: f32,
    font_size: f32,
    width_factor: f32,
) -> Vec<String> {
    let capacity = text_capacity(width, font_size, width_factor);
    let mut lines = Vec::new();
    for forced_line in text.split('\n') {
        wrap_forced_line(forced_line, capacity, &mut lines);
    }
    lines
}

#[cfg(test)]
fn text_capacity(width: f32, font_size: f32, width_factor: f32) -> usize {
    let column_width = font_size * width_factor;
    let columns = width / column_width;
    let nearest = columns.round();
    let pixel_rounding_tolerance = 1.0 / column_width;
    let stable_columns = if (columns - nearest).abs() <= pixel_rounding_tolerance {
        nearest
    } else {
        columns.floor()
    };
    stable_columns.max(MIN_LAYOUT_WIDTH) as usize
}

#[cfg(test)]
fn wrap_forced_line(text: &str, capacity: usize, lines: &mut Vec<String>) {
    if text.is_empty() {
        lines.push(String::new());
        return;
    }

    let mut line = String::new();
    let mut segment_start = 0;
    for (segment_end, _) in linebreaks(text) {
        let segment = &text[segment_start..segment_end];
        append_breakable_segment(segment, capacity, &mut line, lines);
        segment_start = segment_end;
    }
    push_wrapped_line(line, lines);
}

#[cfg(test)]
fn append_breakable_segment(
    segment: &str,
    capacity: usize,
    line: &mut String,
    lines: &mut Vec<String>,
) {
    if !line.is_empty() && text_display_columns(line) + text_display_columns(segment) > capacity {
        lines.push(std::mem::take(line).trim_end().to_string());
        line.push_str(segment.trim_start());
        return;
    }
    line.push_str(segment);
}

#[cfg(test)]
fn push_wrapped_line(line: String, lines: &mut Vec<String>) {
    lines.push(line.trim_end().to_string());
}

pub(super) fn text_display_columns(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}

pub(super) fn css_px(value: &str) -> Option<f32> {
    css_number(value).filter(|value| *value >= 0.0)
}

fn css_number(value: &str) -> Option<f32> {
    parse_layout_value::<f32>(value.trim().strip_suffix("px").unwrap_or(value.trim()))
        .filter(|value| value.is_finite())
}

pub(super) fn border_color(value: &str) -> Option<String> {
    let parts = css_value_components(value);
    parts
        .iter()
        .find(|part| is_css_color(part))
        .map(|part| (*part).to_string())
}

pub(super) fn single_border_color(value: &str) -> Option<String> {
    let mut parts = css_value_components(value).into_iter();
    let color = parts.next().filter(|part| is_css_color(part))?;
    parts.next().is_none().then(|| color.to_string())
}

pub(super) fn css_value_components(value: &str) -> Vec<&str> {
    let mut components = Vec::new();
    let mut start = None;
    let mut depth = 0_usize;
    for (index, character) in value.char_indices() {
        match character {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if character.is_ascii_whitespace() && depth == 0 {
            if let Some(component_start) = start.take() {
                components.push(&value[component_start..index]);
            }
        } else if start.is_none() {
            start = Some(index);
        }
    }
    if let Some(component_start) = start {
        components.push(&value[component_start..]);
    }
    components
}

#[cfg(test)]
#[path = "document_tests.rs"]
mod tests;
