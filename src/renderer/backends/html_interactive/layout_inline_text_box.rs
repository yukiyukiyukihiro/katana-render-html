use super::{AtomicLineMetrics, CssStyle, HtmlDocumentNode, InlineMeasurement};
use crate::renderer::backends::html_interactive::{
    constants::MIN_LAYOUT_WIDTH,
    document::{node_text, wrap_text_with_style},
    style::CssVerticalAlign,
};
use taffy::style::{AlignItems, AlignItemsKeyword, Display};

#[cfg(test)]
#[path = "layout_inline_flex_alignment_tests.rs"]
mod alignment_tests;

pub(super) fn measure(
    node: &HtmlDocumentNode,
    inherited: &CssStyle,
    available: f32,
) -> Option<AtomicLineMetrics> {
    let (tag, attributes, children) = element_parts(node)?;
    let (style, text, flex) = prepare_text_box(tag, attributes, children, inherited, available)?;
    let style = &style;
    let width = InlineMeasurement::inline_element_width(children, style, available);
    let outer_width = width - style.margin_left - style.margin_right;
    let lines = wrap_text_with_style(
        &text,
        style.content_width(outer_width).max(MIN_LAYOUT_WIDTH),
        style,
    );
    let content_height = lines.len() as f32 * style.line_height;
    let height = outer_height(style, content_height);
    let margin_height = style.margin_top + height + style.margin_bottom;
    let baseline = text_box_baseline(
        style,
        &text,
        &lines,
        flex,
        height,
        content_height,
        margin_height,
    )?;
    Some(AtomicLineMetrics {
        width,
        height: margin_height,
        baseline,
    })
}

type ElementParts<'a> = (&'a str, &'a [(String, String)], &'a [HtmlDocumentNode]);
fn element_parts(node: &HtmlDocumentNode) -> Option<ElementParts<'_>> {
    let HtmlDocumentNode::Element {
        tag,
        attributes,
        children,
        ..
    } = node
    else {
        return None;
    };
    Some((tag, attributes, children))
}

fn text_box_baseline(
    style: &CssStyle,
    text: &str,
    lines: &[String],
    flex: bool,
    height: f32,
    content_height: f32,
    margin_height: f32,
) -> Option<f32> {
    /* WHY: CSS 2.2 §10.8.1 に従い、通常は最終行、overflow が visible 以外なら下マージン端を揃える。 */
    if flex {
        return Some(
            style.margin_top
                + text_baseline(text, style)?
                + flex_cross_alignment(style, height, content_height),
        );
    }
    if style.clips_overflow() || lines.is_empty() {
        return Some(margin_height);
    }
    Some(
        style.margin_top + content_height - style.line_height
            + text_baseline(lines.last()?, style)?,
    )
}

fn prepare_text_box(
    tag: &str,
    attributes: &[(String, String)],
    children: &[HtmlDocumentNode],
    inherited: &CssStyle,
    available: f32,
) -> Option<(CssStyle, String, bool)> {
    if children.is_empty()
        || !children
            .iter()
            .all(|node| matches!(node, HtmlDocumentNode::Text(_)))
    {
        return None;
    }
    let mut style = CssStyle::from_element(tag, attributes, inherited);
    if !style.inline_block || style.is_out_of_flow() {
        return None;
    }
    let flex = style.display == Display::Flex;
    if !flex
        && (!style.inline_atomic
            || style.display != Display::Block
            || style.vertical_align != CssVerticalAlign::Baseline
            || matches!(tag, "button" | "input" | "select" | "textarea"))
    {
        return None;
    }
    let text = node_text(children);
    if text.is_empty() {
        return None;
    }
    style.resolve_margin_against_inline_size(available);
    style.resolve_text_line_height(children);
    Some((style, text, flex))
}

fn outer_height(style: &CssStyle, content_height: f32) -> f32 {
    let preferred = style.height.map_or_else(
        || style.intrinsic_outer_height(content_height),
        |height| style.outer_height(height),
    );
    style
        .max_height
        .map_or(preferred, |max| preferred.min(style.outer_height(max)))
        .max(style.minimum_outer_height())
}

fn flex_cross_alignment(style: &CssStyle, height: f32, content_height: f32) -> f32 {
    let extra = (style.content_height(height) - content_height).max(0.0);
    /* WHY: 安全指定で従来の位置を変えないため、safe 指定は独自のベースライン補正に含めない。 */
    match style
        .align_items
        .filter(|alignment| !alignment.is_safe())
        .map(AlignItems::keyword)
    {
        Some(AlignItemsKeyword::Center) => extra / 2.0,
        Some(AlignItemsKeyword::End | AlignItemsKeyword::FlexEnd) => extra,
        _ => 0.0,
    }
}

fn text_baseline(text: &str, style: &CssStyle) -> Option<f32> {
    style
        .line_baseline(text)
        .map(|baseline| style.border_top_width() + style.padding_top + baseline)
}
