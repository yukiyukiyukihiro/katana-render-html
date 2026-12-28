use crate::renderer::backends::html_css_rule::parse_declarations;
use crate::renderer::backends::html_dom_helpers::attribute_value;
use markup5ever_rcdom::{Handle, NodeData};
use std::collections::HashMap;
use std::rc::Rc;

pub(super) type Baselines = HashMap<usize, f64>;

#[path = "html_document_svg_flex_label_dom.rs"]
mod dom;
use dom::{attr, element, leaf_text, only_child, pixels, style};

struct Label {
    fallback: Handle,
    content: Handle,
    center: f64,
    height: f64,
}

const SVG: &str = "http://www.w3.org/2000/svg";
const HTML: &str = "http://www.w3.org/1999/xhtml";
const HALF: f64 = 0.5;
const SUBPIXEL_SCALE: f64 = 64.0;

pub(super) fn baselines(switch: &Handle) -> Option<Baselines> {
    let label = baseline_nodes(switch)?;
    let spans = label.fallback.children.borrow();
    let lines = label.content.children.borrow();
    let x = attr(&label.fallback, "x")?;
    if spans.len() < 2
        || attr(&label.fallback, "y")? != attr(spans.first()?, "y")?
        || lines.len() != 2 * spans.len() - 1
        || !lines
            .iter()
            .skip(1)
            .step_by(2)
            .all(|n| element(n, HTML, "br").is_some())
    {
        return None;
    }
    let positions = baseline_positions(&spans, &lines, &x)?;
    let projected = centered_lines(label.center, label.height, &positions)?;
    Some(
        spans
            .iter()
            .zip(projected)
            .map(|(span, y)| (Rc::as_ptr(span) as usize, y))
            .collect(),
    )
}
fn baseline_nodes(switch: &Handle) -> Option<Label> {
    let children = switch.children.borrow();
    let [foreign, text] = children.as_slice() else {
        return None;
    };
    let object = element(foreign, SVG, "foreignObject")?;
    let fallback = element(text, SVG, "text")?;
    if !valid_fallback(&fallback)? {
        return None;
    }
    let container = only_child(&object)?;
    let wrapper = only_child(&container)?;
    let content = only_child(&wrapper)?;

    let (center, height) = label_metrics(&container, &wrapper, &content, &fallback)?;
    Some(Label {
        fallback,
        content,
        center,
        height,
    })
}
fn label_metrics(
    container: &Handle,
    wrapper: &Handle,
    content: &Handle,
    fallback: &Handle,
) -> Option<(f64, f64)> {
    let flex = style(container)?;
    let label = style(content)?;
    if flex.get("display")? != "flex"
        || !matches!(
            flex.get("align-items")?.as_str(),
            "center" | "unsafe center"
        )
        || label.get("display")? != "inline-block"
        || *label.get("font-size")? != attr(fallback, "font-size")?
        || *label.get("font-family")? != attr(fallback, "font-family")?
        || !matches!(style(wrapper)?.get("font-size")?.as_str(), "0" | "0px")
    {
        return None;
    }
    let center = pixels(flex.get("padding-top")?)? + pixels(flex.get("height")?)? * HALF;
    let size = pixels(label.get("font-size")?)?;
    let line_height = match label.get("line-height")?.parse::<f64>() {
        Ok(value) => value,
        Err(error) => {
            tracing::debug!(?error, "invalid SVG line height");
            return None;
        }
    };

    Some((center, size * line_height))
}
fn valid_fallback(fallback: &Handle) -> Option<bool> {
    Some(
        attr(fallback, "text-anchor")? == "middle"
            && !attr(fallback, "style")
                .is_some_and(|style| parse_declarations(&style).iter().any(|d| d.name != "fill")),
    )
}

fn baseline_positions(spans: &[Handle], lines: &[Handle], x: &str) -> Option<Vec<f64>> {
    let mut positions = Vec::with_capacity(spans.len());
    for (span, line) in spans.iter().zip(lines.iter().step_by(2)) {
        let span = element(span, SVG, "tspan")?;
        if attr(&span, "x")? != x || leaf_text(&only_child(&span)?)? != leaf_text(line)? {
            return None;
        }
        positions.push(match attr(&span, "y")?.parse::<f64>() {
            Ok(value) => value,
            Err(error) => {
                tracing::debug!(?error, "invalid SVG tspan position");
                return None;
            }
        });
    }
    Some(positions)
}

fn centered_lines(center: f64, height: f64, positions: &[f64]) -> Option<Vec<f64>> {
    /* WHY: 整数の等間隔で書き出された代替表示に限り、中央の行からフォントの上昇量を復元する。 */
    let first = *positions.first()?;
    if !center.is_finite()
        || !height.is_finite()
        || height < 1.0
        || first.fract() != 0.0
        || positions.windows(2).any(|p| p[1] - p[0] != height.round())
    {
        return None;
    }
    let midpoint = (first + *positions.last()?) * HALF;
    /* WHY: CSSの行高は1/64px単位で保持し、各行の描画時にだけローカル座標を丸める。 */
    let step = (height * SUBPIXEL_SCALE).floor() / SUBPIXEL_SCALE;
    let ascent = (midpoint - center + step * HALF).round();
    if !(0.0..=step).contains(&ascent) {
        return None;
    }
    let top = center - step * positions.len() as f64 * HALF;
    positions
        .iter()
        .enumerate()
        .map(|(i, old)| {
            let baseline = top + ascent + i as f64 * step;
            ((baseline - old).abs() < 1.0).then_some(baseline.round())
        })
        .collect()
}
