const AVAILABLE_WIDTH: f32 = 48.0;
const CONTAINER_WIDTH: f32 = 640.0;
const ITEM_WIDTH: f32 = 24.0;

use super::*;

#[test]
fn flow_helpers_ignore_formatting_whitespace_and_measure_text() {
    let whitespace = HtmlDocumentNode::Text("  \n ".to_string());
    let text = HtmlDocumentNode::Text("abcd".to_string());
    let japanese = HtmlDocumentNode::Text("案件概要".to_string());

    assert!(!is_layout_item(&whitespace));
    assert!(is_layout_item(&text));
    assert!(intrinsic_text_width(&text, &CssStyle::browser_default()) > 30.0);
    assert!(
        intrinsic_text_width(&japanese, &CssStyle::browser_default())
            > intrinsic_text_width(&text, &CssStyle::browser_default())
    );
}

#[test]
fn parsed_inline_content_uses_real_projection_for_intrinsic_measurement() -> Result<(), String> {
    let short = projected_width("<section><p>本文</p></section>")?;
    let long = projected_width("<section><p>案件概要と長い説明</p></section>")?;
    assert!(long > short, "long={long}, short={short}");
    Ok(())
}

#[test]
fn parsed_whitespace_and_inline_child_keep_layout_content() -> Result<(), String> {
    let empty = projected_width("<section><p> \n </p></section>")?;
    let collapsed = projected_width("<section><p> 本文 </p></section>")?;
    let repeated = projected_width("<section><p> \n 本文 \n </p></section>")?;
    let plain = projected_width("<section><p>本文</p></section>")?;
    let inline = projected_width("<section><p><span>本文</span></p></section>")?;
    assert_eq!(empty, 0.0);
    assert!(collapsed > empty);
    assert!((repeated - collapsed).abs() <= f32::EPSILON);
    assert!(
        (inline - plain).abs() <= f32::EPSILON,
        "inline={inline}, plain={plain}"
    );
    Ok(())
}

fn projected_width(markup: &str) -> Result<f32, String> {
    let document = HtmlDocument::parse(markup);
    let nodes = document.interactive_nodes_with_styles(&HashMap::new());
    let node = nodes
        .iter()
        .find_map(|node| find_tag(node, "p"))
        .ok_or("parsed section must be projected")?;
    let style = item_style(node, &CssStyle::browser_default(), AVAILABLE_WIDTH, 1);
    assert!(
        is_layout_item(node),
        "a projected paragraph is a layout item"
    );
    Ok(intrinsic_layout_width(node, &style, AVAILABLE_WIDTH))
}

#[test]
fn padded_flex_shrink_matches_independent_chrome_measurement() -> Result<(), String> {
    use taffy::prelude::{TaffyMaxContent, TaffyTree};
    let mut tree: TaffyTree<()> = TaffyTree::new();
    let plain = super::super::leaf_style(CssStyle::browser_default(), 720.0, 20.0, 640.0);
    let first = tree.new_leaf(plain).map_err(test_error)?;
    let mut badge = CssStyle::browser_default();
    badge.padding_left = 10.0;
    badge.padding_right = 10.0;
    let second = tree
        .new_leaf(super::super::leaf_style(badge, 80.0, 20.0, 640.0))
        .map_err(test_error)?;
    let root = tree
        .new_with_children(padded_flex_parent(), &[first, second])
        .map_err(test_error)?;
    tree.disable_rounding();
    tree.compute_layout(root, taffy::geometry::Size::MAX_CONTENT)
        .map_err(test_error)?;
    let width = tree.layout(second).map_err(test_error)?.size.width;
    assert!((width - 65.84375).abs() <= 1.0 / 64.0, "width {width}");
    Ok(())
}

fn padded_flex_parent() -> taffy::Style {
    let defaults: taffy::Style = taffy::Style::default();
    taffy::Style {
        display: Display::Flex,
        size: taffy::geometry::Size {
            width: taffy::style_helpers::length(CONTAINER_WIDTH),
            ..defaults.size
        },
        gap: taffy::geometry::Size {
            width: taffy::style_helpers::length(ITEM_WIDTH),
            ..defaults.gap
        },
        ..defaults
    }
}

fn test_error(error: taffy::TaffyError) -> String {
    error.to_string()
}

#[test]
fn test_error_preserves_real_taffy_child_failure() -> Result<(), String> {
    let mut tree: taffy::TaffyTree<()> = taffy::TaffyTree::new();
    let parent = tree.new_leaf(taffy::Style::default()).map_err(test_error)?;
    let error = tree
        .child_at_index(parent, 0)
        .err()
        .ok_or("child failure missing")?;
    assert!(matches!(
        &error,
        taffy::TaffyError::ChildIndexOutOfBounds {
            child_index: 0,
            child_count: 0,
            ..
        }
    ));
    assert_eq!(test_error(error.clone()), error.to_string());
    assert_eq!(
        projected_width("<div>no paragraph</div>").err(),
        Some("parsed section must be projected".to_string())
    );
    Ok(())
}
