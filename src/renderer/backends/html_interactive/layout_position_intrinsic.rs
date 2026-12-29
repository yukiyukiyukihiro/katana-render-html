use super::super::super::html_document::HtmlDocumentNode;
use super::super::layout_flow_measure::{intrinsic_text_width, longest_unbreakable_width};
use super::super::layout_inline::InlineMeasurement;
use super::super::style::{CssLength, CssPosition, CssStyle, CssTaffyLengthAuto};
use taffy::prelude::Display;

#[path = "layout_position_intrinsic_input.rs"]
mod input;

use input::{InlineEdges, IntrinsicAggregate, PositionedIntrinsicContribution};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PositionedIntrinsicWidths {
    pub(super) min_content: f32,
    pub(super) max_content: f32,
}

pub(super) fn positioned_intrinsic_widths(
    children: &[HtmlDocumentNode],
    inherited: &CssStyle,
) -> Option<PositionedIntrinsicWidths> {
    positioned_intrinsic_contribution(children, inherited).map(|value| value.widths)
}

fn positioned_intrinsic_contribution(
    children: &[HtmlDocumentNode],
    inherited: &CssStyle,
) -> Option<PositionedIntrinsicContribution> {
    if !inherited
        .text_wrap_provenance
        .supports_positioned_intrinsic_widths()
    {
        return None;
    }
    let mut aggregate = IntrinsicAggregate::default();
    for child in children {
        match positioned_child_widths(child, inherited)? {
            Some((widths, inline, edges)) if inline => {
                aggregate.push_inline(widths, edges, inherited)
            }
            Some((widths, _, _)) => aggregate.push_block(widths),
            None => {}
        }
    }
    Some(aggregate.finish())
}

fn positioned_child_widths(
    node: &HtmlDocumentNode,
    inherited: &CssStyle,
) -> Option<Option<(PositionedIntrinsicWidths, bool, InlineEdges)>> {
    match node {
        HtmlDocumentNode::Text(text) => Some(Some(positioned_text_widths(node, text, inherited))),
        HtmlDocumentNode::Element {
            tag,
            attributes,
            children,
            ..
        } => positioned_element_node_widths(tag, attributes, children, inherited),
    }
}

fn positioned_text_widths(
    node: &HtmlDocumentNode,
    text: &str,
    style: &CssStyle,
) -> (PositionedIntrinsicWidths, bool, InlineEdges) {
    (
        PositionedIntrinsicWidths {
            min_content: longest_unbreakable_width(text, style),
            max_content: intrinsic_text_width(node, style),
        },
        true,
        text_edges(text, style),
    )
}

fn positioned_element_node_widths(
    tag: &str,
    attributes: &[(String, String)],
    children: &[HtmlDocumentNode],
    inherited: &CssStyle,
) -> Option<Option<(PositionedIntrinsicWidths, bool, InlineEdges)>> {
    let style = CssStyle::from_element(tag, attributes, inherited);
    if !style
        .text_wrap_provenance
        .supports_positioned_intrinsic_widths()
    {
        return None;
    }
    if style.inline_block && style.white_space != inherited.white_space {
        return None;
    }
    positioned_element_widths(tag, children, style)
}

fn text_edges(text: &str, style: &CssStyle) -> InlineEdges {
    let space_width = || InlineMeasurement::text_width(" ", style);
    InlineEdges {
        leading_space: text
            .chars()
            .next()
            .filter(|character| is_css_whitespace(*character))
            .map(|_| space_width()),
        trailing_space: text
            .chars()
            .next_back()
            .filter(|character| is_css_whitespace(*character))
            .map(|_| space_width()),
        has_content: text.chars().any(|character| !is_css_whitespace(character)),
    }
}

fn is_css_whitespace(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\n' | '\r' | '\u{000c}')
}

fn positioned_element_widths(
    tag: &str,
    children: &[HtmlDocumentNode],
    style: CssStyle,
) -> Option<Option<(PositionedIntrinsicWidths, bool, InlineEdges)>> {
    if matches!(style.position, CssPosition::Absolute | CssPosition::Fixed)
        || style.display == Display::None
    {
        return Some(None);
    }
    if !supported_child(tag, &style) {
        return None;
    }
    positioned_supported_element_widths(children, style).map(Some)
}

fn positioned_supported_element_widths(
    children: &[HtmlDocumentNode],
    style: CssStyle,
) -> Option<(PositionedIntrinsicWidths, bool, InlineEdges)> {
    let contribution = positioned_intrinsic_contribution(children, &style)?;
    let widths = contribution.widths;
    let outer_width = style.intrinsic_outer_width(0.0) + style.margin_left + style.margin_right;
    let edges = InlineEdges {
        has_content: contribution.edges.has_content || outer_width != 0.0,
        ..contribution.edges
    };
    Some((
        PositionedIntrinsicWidths {
            min_content: style.intrinsic_outer_width(widths.min_content)
                + style.margin_left
                + style.margin_right,
            max_content: style.intrinsic_outer_width(widths.max_content)
                + style.margin_left
                + style.margin_right,
        },
        style.inline_block,
        edges,
    ))
}

fn supported_child(tag: &str, style: &CssStyle) -> bool {
    !matches!(tag, "img" | "input" | "select" | "textarea" | "button")
        && !matches!(style.display, Display::Flex | Display::Grid)
        && !style.explicit_width
        && style.width.is_none()
        && style.min_width.is_none()
        && style.max_width.is_none()
        && !has_percentage_box_override(style)
}

fn has_percentage_box_override(style: &CssStyle) -> bool {
    style
        .taffy_box_overrides
        .padding
        .iter()
        .flatten()
        .any(|value| matches!(value, CssLength::Percent(_)))
        || style
            .taffy_box_overrides
            .margin
            .iter()
            .flatten()
            .any(|value| matches!(value, CssTaffyLengthAuto::Length(CssLength::Percent(_))))
}

#[cfg(test)]
#[path = "layout_position_intrinsic_local_tests.rs"]
mod tests;
