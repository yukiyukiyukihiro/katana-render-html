use super::super::super::html_document::{HtmlDocument, HtmlDocumentNode};
use super::super::layout::HtmlLayoutRenderer;
use super::super::style::{CssLength, CssStyle};
use super::{find_tag, item_style, measured_widths};
use crate::renderer::backends::html_browser::HtmlBrowserViewport;
use crate::renderer::backends::html_interactive::parse_layout_value;
use std::collections::HashMap;

const CONTAINER_WIDTH: f32 = 100.0;
const EXPLICIT_CHILD_WIDTH: f32 = 200.0;

#[test]
fn row_stretch_expands_auto_height_children_to_the_explicit_cross_size() -> Result<(), String> {
    let svg = rendered_flex_svg(
        "<section style=\"display:flex;align-items:stretch;width:300px;height:100px;background:red\"><div style=\"width:150px;background:#008000\"></div><div style=\"width:150px;background:#008000\"></div></section>",
    )?;
    assert!(
        svg.contains(r##"<rect x="8" y="8" width="150" height="100" fill="#008000"/>"##)
            && svg.contains(r##"<rect x="158" y="8" width="150" height="100" fill="#008000"/>"##),
        "{svg}"
    );
    Ok(())
}

#[test]
fn row_default_and_reverse_stretch_auto_children_to_the_cross_size() -> Result<(), String> {
    let default_svg = rendered_flex_svg(
        "<section style=\"display:flex;width:300px;height:100px\"><div style=\"width:150px;background:#008000\"></div><div style=\"width:150px;background:#008000\"></div></section>",
    )?;
    let reverse_svg = rendered_flex_svg(
        "<section style=\"display:flex;flex-direction:row-reverse;width:300px;height:100px\"><div style=\"width:150px;background:#008000\"></div><div style=\"width:150px;background:#008000\"></div></section>",
    )?;
    let normal_svg = rendered_flex_svg(
        "<section style=\"display:flex;align-items:normal;justify-content:normal;width:300px;height:100px\"><div style=\"width:150px;background:#008000\"></div><div style=\"width:150px;background:#008000\"></div></section>",
    )?;
    let normal_reverse_svg = rendered_flex_svg(
        "<section style=\"display:flex;flex-direction:row-reverse;align-items:normal;justify-content:normal;width:300px;height:100px\"><div style=\"width:150px;background:#008000\"></div><div style=\"width:150px;background:#008000\"></div></section>",
    )?;
    assert_stretched_green_rects(&default_svg);
    assert_stretched_green_rects(&reverse_svg);
    assert_stretched_green_rects(&normal_svg);
    assert_stretched_green_rects(&normal_reverse_svg);
    assert_eq!(normal_svg, default_svg);
    Ok(())
}

#[test]
fn row_stretch_preserves_explicit_child_height_and_flex_start_auto_height() -> Result<(), String> {
    let fixed_svg = rendered_flex_svg(
        "<section style=\"display:flex;width:300px;height:100px\"><div style=\"width:150px;height:20px;background:#008000\"></div><div style=\"width:150px;height:20px;background:#008000\"></div></section>",
    )?;
    let start_svg = rendered_flex_svg(
        "<section style=\"display:flex;align-items:flex-start;width:300px;height:100px\"><div style=\"width:150px;background:#008000\"></div><div style=\"width:150px;background:#008000\"></div></section>",
    )?;
    assert!(fixed_svg.contains(r##"<rect x="8" y="8" width="150" height="20" fill="#008000"/>"##));
    assert!(
        fixed_svg.contains(r##"<rect x="158" y="8" width="150" height="20" fill="#008000"/>"##)
    );
    assert!(start_svg.contains(r##"<rect x="8" y="8" width="150" height="1" fill="#008000"/>"##));
    assert!(start_svg.contains(r##"<rect x="158" y="8" width="150" height="1" fill="#008000"/>"##));
    Ok(())
}

#[test]
fn wrapped_auto_child_keeps_remeasured_content_height() -> Result<(), String> {
    let wrapped_svg = rendered_flex_svg(
        "<section style=\"display:flex;flex-wrap:wrap;width:120px\"><div style=\"width:120px;background:#008000\">a long line that wraps into multiple lines</div></section>",
    )?;
    let block_svg = rendered_flex_svg(
        "<section style=\"width:120px\"><div style=\"width:120px;background:#008000\">a long line that wraps into multiple lines</div></section>",
    )?;
    let wrapped_heights = green_rect_heights(&wrapped_svg);
    let block_heights = green_rect_heights(&block_svg);
    assert_eq!(wrapped_heights, block_heights);
    assert!(wrapped_heights.first().is_some_and(|height| *height > 1.0));
    Ok(())
}

#[test]
fn explicit_cross_width_reaches_colored_svg_bounds() -> Result<(), String> {
    let svg = rendered_flex_svg(
        "<section style=\"display:flex;flex-direction:column;align-items:flex-start;width:100px;background:#123456\"><div style=\"width:200px;height:20px;background:#dc2626\">fixed</div></section>",
    )?;
    assert!(
        svg.contains(r##"<rect x="8" y="8" width="200" height="20" fill="#dc2626"/>"##),
        "{svg}"
    );
    Ok(())
}

#[test]
fn explicit_width_is_unchanged_for_row_and_block_parents() -> Result<(), String> {
    for parent_display in ["display:flex;flex-direction:row", "display:block"] {
        let markup = format!(
            "<section style=\"{parent_display};width:100px\"><div style=\"width:200px;height:20px\">fixed</div></section>"
        );
        let (child, parent, child_style) = projected_flex_pair(&markup)?;
        assert_eq!(
            measured_widths(&[&child], &[child_style], CONTAINER_WIDTH, &parent),
            [EXPLICIT_CHILD_WIDTH]
        );
    }
    Ok(())
}

#[test]
fn centered_column_cross_size_reaches_public_svg_geometry() -> Result<(), String> {
    let svg = rendered_flex_svg(
        "<section style=\"display:flex;flex-direction:column;align-items:center;width:100px\"><div style=\"width:40px;height:20px;background:#dc2626\">center</div></section>",
    )?;
    assert!(
        svg.contains(r##"<rect x="38" y="8" width="40" height="20" fill="#dc2626"/>"##),
        "{svg}"
    );
    Ok(())
}

fn assert_stretched_green_rects(svg: &str) {
    assert!(svg.contains(r##"<rect x="8" y="8" width="150" height="100" fill="#008000"/>"##));
    assert!(svg.contains(r##"<rect x="158" y="8" width="150" height="100" fill="#008000"/>"##));
}

fn green_rect_heights(svg: &str) -> Vec<f32> {
    svg.split("<rect ")
        .filter(|rect| rect.contains("fill=\"#008000\""))
        .filter_map(|rect| {
            rect.split("height=\"")
                .nth(1)
                .and_then(|value| value.split('"').next())
                .and_then(parse_layout_value)
        })
        .collect()
}

#[path = "html_flex_cross_size_width_column.rs"]
mod width_column;
use width_column::{projected_flex_pair, rendered_flex_svg};
