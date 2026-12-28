use super::{AtomicLineMetrics, CssStyle, HtmlDocumentNode};
use crate::renderer::backends::html_interactive::{
    constants::MIN_LAYOUT_WIDTH,
    control_style::ua_control_style,
    document::node_text,
    layout_controls::button_size,
    layout_input::{text_input_size, uses_native_text_input_frame},
    style::CssPosition,
    types::ElementRenderContext,
};
use taffy::style::Display;

pub(super) fn measure(
    node: &HtmlDocumentNode,
    inherited: &CssStyle,
    available: f32,
) -> Option<AtomicLineMetrics> {
    let (node_id, tag, attributes, children) = control_parts(node)?;
    /* WHY: Linux の標準フォームは日本語ラベルと欧文入力欄で異なる書体を使う。 */
    /* WHY: 独自寸法や flex の配置はそれぞれのレイアウトに委ねる。 */
    if !cfg!(target_os = "linux")
        || !(tag == "button" || tag == "input" && uses_native_text_input_frame(attributes))
    {
        return None;
    }
    let style = eligible_style(tag, attributes, children, inherited, available)?;
    let (width, height, control, label) =
        control_dimensions(node_id, tag, attributes, children, &style, available);
    let (above, below) = control.line_metrics(&label)?;
    /* WHY: 既定の UA 規則も padding と border を宣言する。実際の内容領域に文字を配置する。 */
    let top = control.border_top_width() + control.padding_top;
    let bottom = control.border_bottom_width() + control.padding_bottom;
    let baseline = top + (height - top - bottom - (above + below).round()) / 2.0 + above.round();
    Some(AtomicLineMetrics {
        width: (width + style.margin_left + style.margin_right).max(MIN_LAYOUT_WIDTH),
        height: height + style.margin_top + style.margin_bottom,
        baseline: baseline + style.margin_top,
    })
}

fn eligible_style(
    tag: &str,
    attributes: &[(String, String)],
    children: &[HtmlDocumentNode],
    inherited: &CssStyle,
    available: f32,
) -> Option<CssStyle> {
    let mut style = CssStyle::from_element(tag, attributes, inherited);
    if !style.inline_block
        || matches!(style.display, Display::None | Display::Flex | Display::Grid)
        || matches!(style.position, CssPosition::Fixed | CssPosition::Absolute)
        || style.height.is_some()
        || style.explicit_width
        || style.appearance_none
    {
        return None;
    }
    style.resolve_margin_against_inline_size(available);
    style.resolve_text_line_height(children);
    Some(style)
}

type ControlParts<'a> = (u64, &'a str, &'a [(String, String)], &'a [HtmlDocumentNode]);
fn control_parts(node: &HtmlDocumentNode) -> Option<ControlParts<'_>> {
    let HtmlDocumentNode::Element {
        node_id,
        tag,
        attributes,
        children,
    } = node
    else {
        return None;
    };
    Some((*node_id, tag, attributes, children))
}

fn control_dimensions(
    node_id: u64,
    tag: &str,
    attributes: &[(String, String)],
    children: &[HtmlDocumentNode],
    style: &CssStyle,
    available: f32,
) -> (f32, f32, CssStyle, String) {
    if tag == "input" {
        let control = ua_control_style(style);
        let (width, height) = text_input_size(attributes, &control, available);
        /* WHY: 入力内容や placeholder の文字種で入力欄を移動させない。 */
        return (width, height, control, String::from("0"));
    }
    let element = ElementRenderContext {
        node_id,
        tag,
        attributes,
        children,
    };
    let (width, height, control) = button_size(element, style, available);
    (width, height, control, node_text(children))
}

#[cfg(all(test, target_os = "linux"))]
#[path = "layout_inline_control_metrics_tests.rs"]
mod tests;
