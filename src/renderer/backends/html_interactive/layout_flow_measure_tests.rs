use super::super::style::{CssGridTrack, CssGridTrackBreadth};
use super::intrinsic::{intrinsic_layout_width, is_layout_item};
use super::{CssStyle, Display, intrinsic_text_width};
use super::{automatic_row_min_width, find_tag, item_style, measured_widths};
use crate::renderer::backends::html_document::{HtmlDocument, HtmlDocumentNode};
use crate::renderer::backends::html_interactive::style::CssLength;
use std::collections::HashMap;

#[test]
fn nowrap_flex_leaf_uses_intrinsic_auto_min_width() -> Result<(), String> {
    let document = HtmlDocument::parse(
        "<section style='display:flex;flex-direction:row;width:1px;justify-content:unsafe flex-end'><div style='font-size:0;text-align:right'><span style='font-size:12px;white-space:nowrap'>Amazon S3</span></div></section>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let parent = nodes
        .iter()
        .find_map(|node| find_tag(node, "section"))
        .ok_or("section projection missing")?;
    let child = find_tag(parent, "div").ok_or("flex child projection missing")?;
    let parent_style = item_style(parent, &CssStyle::browser_default(), 1.0, 1);
    let child_style = item_style(child, &parent_style, 1.0, 1);
    let measured = automatic_row_min_width(child, &child_style, &parent_style, 1.0)
        .ok_or("automatic min width missing")?;
    assert!(measured > 1.0, "measured={measured}");
    Ok(())
}

#[test]
fn automatic_row_min_width_applies_normal_and_preserves_explicit_min_width() -> Result<(), String> {
    let document = HtmlDocument::parse(
        "<section style='display:flex;flex-direction:row;width:1px'><div>Amazon S3</div><p style='white-space:nowrap;min-width:3px'>Amazon S3</p></section>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let parent = nodes
        .iter()
        .find_map(|node| find_tag(node, "section"))
        .ok_or("section projection missing")?;
    let parent_style = item_style(parent, &CssStyle::browser_default(), 1.0, 2);
    for (tag, expected) in [("div", true), ("p", false)] {
        let child = find_tag(parent, tag).ok_or("flex child projection missing")?;
        let style = item_style(child, &parent_style, 1.0, 2);
        assert_eq!(
            automatic_row_min_width(child, &style, &parent_style, 1.0).is_some(),
            expected
        );
    }
    Ok(())
}

#[test]
fn parsed_column_flex_nonstretch_clamps_cross_size() -> Result<(), String> {
    let document = HtmlDocument::parse(
        "<section style=\"display:flex;flex-direction:column;align-items:flex-start\">section prefix<div>unrelated text</div><p id=target>an unbroken cross-axis item with intrinsic width</p></section>",
    );
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let section = nodes
        .iter()
        .find_map(|node| find_tag(node, "section"))
        .ok_or("section projection missing")?;
    let paragraph = find_tag(section, "p").ok_or("paragraph projection missing")?;
    let inherited = CssStyle::browser_default();
    let container = item_style(section, &inherited, 40.0, 1);
    let child = item_style(paragraph, &container, 40.0, 1);
    let items = [paragraph];
    let styles = [child];
    assert_eq!(measured_widths(&items, &styles, 40.0, &container), [40.0]);

    let mut block = container;
    block.display = Display::Block;
    assert!(measured_widths(&items, &styles, 40.0, &block)[0] > 40.0);
    Ok(())
}

#[test]
fn aligned_column_flex_items_fit_the_available_cross_axis() {
    let text = HtmlDocumentNode::Text("a long unbroken cross-axis item".to_string());
    let inherited = CssStyle::browser_default();
    let mut column = inherited.clone();
    column.display = Display::Flex;
    column.align_items = Some(taffy::style::AlignItems::START);
    for direction in [
        taffy::style::FlexDirection::Column,
        taffy::style::FlexDirection::ColumnReverse,
    ] {
        column.flex_direction = direction;
        assert_eq!(
            measured_widths(&[&text], std::slice::from_ref(&inherited), 40.0, &column),
            [40.0]
        );
    }
}

#[test]
fn explicit_stretch_alignment_expands_flex_column_items() {
    let text = HtmlDocumentNode::Text("item".to_string());
    let styles = [CssStyle::browser_default()];
    let mut column = CssStyle::browser_default();
    column.display = Display::Flex;
    column.flex_direction = taffy::style::FlexDirection::Column;
    column.align_items = Some(taffy::style::AlignItems::STRETCH);

    assert_eq!(measured_widths(&[&text], &styles, 120.0, &column), [120.0]);
}

#[test]
fn flex_start_column_shrink_to_fit_is_clamped_to_available_width() {
    let text = HtmlDocumentNode::Text("a deliberately long intrinsic flex item".to_string());
    let styles = [CssStyle::browser_default()];
    let mut column = CssStyle::browser_default();
    column.display = Display::Flex;
    column.flex_direction = taffy::style::FlexDirection::Column;
    column.align_items = Some(taffy::style::AlignItems::FLEX_START);

    assert_eq!(measured_widths(&[&text], &styles, 120.0, &column), [120.0]);
}

#[test]
fn reassigned_leaf_height_updates_size_and_automatic_minimum() {
    let style = CssStyle::browser_default();
    let mut leaf = super::leaf_style(style.clone(), 80.0, 20.0, 200.0);
    super::assign_leaf_height(&mut leaf, &style, 64.0);
    assert_eq!(leaf.size.height, taffy::style_helpers::length(64.0_f32));
    assert_eq!(leaf.min_size.height, taffy::style_helpers::length(64.0_f32));

    let mut explicit = style;
    explicit.automatic_min_height = false;
    explicit.min_height = 12.0;
    super::assign_leaf_height(&mut leaf, &explicit, 64.0);
    assert_eq!(leaf.min_size.height, taffy::style_helpers::length(12.0_f32));
}

#[path = "layout_flow_measure_box_leaf_tests.rs"]
mod box_leaf;

#[path = "layout_flow_measure_grid_parsed_tests.rs"]
mod grid_parsed;

#[path = "layout_flow_measure_whitespace_parsed_tests.rs"]
mod whitespace_parsed;
