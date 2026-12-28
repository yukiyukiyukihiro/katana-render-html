use super::super::super::html_document::HtmlDocumentNode;
use super::super::layout_flow_axis::logical_flex_direction;
use super::super::layout_media::intrinsic_image_width;
use super::super::layout_text::collapsed_anonymous_text;
use super::super::style::CssStyle;
use super::super::text_metrics::text_width as measured_text_width;
use taffy::prelude::Display;

#[path = "layout_intrinsic_vertical.rs"]
mod vertical;

pub(in crate::renderer::backends::html_interactive) fn is_layout_item(
    node: &HtmlDocumentNode,
) -> bool {
    !matches!(node, HtmlDocumentNode::Text(text) if text.trim().is_empty())
}

pub(in crate::renderer::backends::html_interactive) fn intrinsic_text_width(
    node: &HtmlDocumentNode,
    style: &CssStyle,
) -> f32 {
    intrinsic_styled_node_width(node, style, style.viewport_width)
}

pub(in crate::renderer::backends::html_interactive) fn intrinsic_layout_width(
    node: &HtmlDocumentNode,
    style: &CssStyle,
    available: f32,
) -> f32 {
    if let Some(width) = intrinsic_image_width(node, available, style) {
        return width;
    }
    match node {
        HtmlDocumentNode::Text(text) => measured_text_width(&collapsed_anonymous_text(text), style),
        HtmlDocumentNode::Element { children, .. } => {
            if let Some(width) = vertical::vertical_plan_width(children, style) {
                return width;
            }
            if style.display != Display::Flex {
                style.intrinsic_outer_width(intrinsic_inline_children_width(
                    children, style, available,
                ))
            } else {
                style
                    .intrinsic_outer_width(intrinsic_flex_content_width(children, style, available))
            }
        }
    }
}

fn intrinsic_flex_content_width(
    children: &[HtmlDocumentNode],
    style: &CssStyle,
    available: f32,
) -> f32 {
    let widths = children
        .iter()
        .filter_map(|child| intrinsic_flex_child_width(child, style, available))
        .collect::<Vec<_>>();
    if matches!(
        logical_flex_direction(style),
        taffy::style::FlexDirection::Column | taffy::style::FlexDirection::ColumnReverse
    ) {
        widths.into_iter().reduce(f32::max).unwrap_or(0.0)
    } else {
        let gaps =
            widths.len().saturating_sub(1) as f32 * style.flow_column_gap.unwrap_or(style.gap);
        widths.into_iter().sum::<f32>() + gaps
    }
}

fn intrinsic_inline_children_width(
    children: &[HtmlDocumentNode],
    inherited: &CssStyle,
    available: f32,
) -> f32 {
    let mut maximum = 0.0_f32;
    let mut inline_run = 0.0_f32;
    for child in children {
        if matches!(
            child,
            HtmlDocumentNode::Element { tag, .. } if tag == "br"
        ) {
            maximum = maximum.max(inline_run);
            inline_run = 0.0;
            continue;
        }
        let style = child_style(child, inherited);
        if style.display == Display::None {
            continue;
        }
        let width = intrinsic_inline_child_width(child, &style, available);
        if matches!(child, HtmlDocumentNode::Text(_)) || style.inline_block {
            inline_run += width;
        } else {
            maximum = maximum.max(inline_run).max(width);
            inline_run = 0.0;
        }
    }
    maximum.max(inline_run)
}

fn intrinsic_inline_child_width(node: &HtmlDocumentNode, style: &CssStyle, available: f32) -> f32 {
    let content = if let HtmlDocumentNode::Text(text) = node {
        measured_text_width(&collapsed_inline_text(text), style)
    } else {
        intrinsic_styled_node_width(node, style, available)
    };
    content + style.margin_left + style.margin_right
}

fn collapsed_inline_text(text: &str) -> String {
    let collapsed = text
        .split([' ', '\t', '\n', '\r', '\u{000c}'])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if collapsed.is_empty() {
        return collapsed;
    }
    let leading = text
        .chars()
        .next()
        .is_some_and(|character| matches!(character, ' ' | '\t' | '\n' | '\r' | '\u{000c}'));
    let trailing = text
        .chars()
        .next_back()
        .is_some_and(|character| matches!(character, ' ' | '\t' | '\n' | '\r' | '\u{000c}'));
    format!(
        "{}{}{}",
        if leading { " " } else { "" },
        collapsed,
        if trailing { " " } else { "" }
    )
}

fn intrinsic_styled_node_width(node: &HtmlDocumentNode, style: &CssStyle, available: f32) -> f32 {
    if let Some(width) = style.explicit_width(available) {
        return width;
    }
    if let Some(width) = intrinsic_image_width(node, available, style) {
        return width;
    }
    let measured = match node {
        HtmlDocumentNode::Text(text) => measured_text_width(&collapsed_anonymous_text(text), style),
        HtmlDocumentNode::Element { children, .. } => {
            style.intrinsic_outer_width(intrinsic_inline_children_width(children, style, available))
        }
    };
    style.max_width.map_or(measured, |maximum| {
        measured.min(style.outer_width(maximum.resolve(available)))
    })
}

fn child_style(node: &HtmlDocumentNode, inherited: &CssStyle) -> CssStyle {
    match node {
        HtmlDocumentNode::Element {
            tag, attributes, ..
        } => CssStyle::from_element(tag, attributes, inherited),
        HtmlDocumentNode::Text(_) => inherited.inherited_text_style(),
    }
}

fn intrinsic_flex_child_width(
    node: &HtmlDocumentNode,
    inherited: &CssStyle,
    available: f32,
) -> Option<f32> {
    if !is_layout_item(node) {
        return None;
    }
    let style = child_style(node, inherited);
    if style.display == Display::None {
        return None;
    }
    let width = style
        .explicit_width(available)
        .unwrap_or_else(|| intrinsic_layout_width(node, &style, available));
    Some(width + style.margin_left + style.margin_right)
}

#[path = "layout_min_content.rs"]
mod min_content;

pub(in crate::renderer::backends::html_interactive) use min_content::longest_unbreakable_width;

pub(in crate::renderer::backends::html_interactive) fn min_content_text_width(
    node: &HtmlDocumentNode,
    style: &CssStyle,
) -> f32 {
    min_content::min_content_node_width(node, style)
}

#[cfg(test)]
#[path = "layout_intrinsic_tests.rs"]
mod tests;
