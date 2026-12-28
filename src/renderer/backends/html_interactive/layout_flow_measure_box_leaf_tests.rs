use super::*;

#[test]
fn text_and_grid_items_receive_deterministic_measurements() {
    let text = HtmlDocumentNode::Text("item".to_string());
    let mut inherited = CssStyle::browser_default();
    inherited.font_family = "Noto Sans, sans-serif".to_string();
    let text_style = item_style(&text, &inherited, 100.0, 2);
    assert_eq!(text_style.width, None);

    let mut grid = CssStyle::browser_default();
    grid.display = Display::Grid;
    grid.grid_template_columns = vec![CssGridTrack::Fraction(1.0); 2];
    grid.gap = 10.0;
    let items = [&text, &text];
    let styles = [inherited.clone(), inherited.clone()];
    assert_eq!(measured_widths(&items, &styles, 100.0, &grid), [45.0, 45.0]);
    assert!(measured_widths(&items, &styles, 100.0, &inherited)[0] > 30.0);

    let mut column = inherited.clone();
    column.display = Display::Flex;
    column.flex_direction = taffy::style::FlexDirection::Column;
    assert_eq!(
        measured_widths(&items, &styles, 100.0, &column),
        [100.0, 100.0]
    );
}

#[test]
fn anonymous_flex_text_inherits_typography_without_the_container_box() {
    let text = HtmlDocumentNode::Text("1".to_string());
    let mut container = CssStyle::browser_default();
    container.display = Display::Flex;
    container.width = Some(CssLength::Px(46.0));
    container.height = Some(46.0);
    container.min_width = Some(CssLength::Px(46.0));
    container.padding_left = 7.0;
    container.margin_left = 9.0;
    container.flex_grow = 1.0;
    container.background = Some("#1e3a8a".to_string());
    container.font_size = 20.0;
    container.font_weight = 700;
    container.color = "#ffffff".to_string();

    let anonymous = item_style(&text, &container, 46.0, 1);

    assert_anonymous_box_defaults(&anonymous);
    assert_inherited_typography(&anonymous);
}

fn assert_anonymous_box_defaults(anonymous: &CssStyle) {
    assert_eq!(anonymous.width, None);
    assert_eq!(anonymous.height, None);
    assert_eq!(anonymous.min_width, None);
    assert_eq!(anonymous.padding_left, 0.0);
    assert_eq!(anonymous.margin_left, 0.0);
    assert_eq!(anonymous.flex_grow, 0.0);
    assert_eq!(anonymous.background, None);
}

fn assert_inherited_typography(anonymous: &CssStyle) {
    assert_eq!(anonymous.font_size, 20.0);
    assert_eq!(anonymous.font_weight, 700);
    assert_eq!(anonymous.color, "#ffffff");
}

#[test]
fn leaf_style_forwards_typed_flex_basis_to_taffy() {
    let mut style = CssStyle::browser_default();
    style.flex_basis = Some(CssLength::Percent(0.0));
    style.padding_left = 8.0;
    style.padding_right = 8.0;
    let leaf = super::super::leaf_style(style, 80.0, 20.0, 200.0);
    assert_eq!(leaf.flex_basis, taffy::style_helpers::percent(0.0_f32));

    let mut percentage = CssStyle::browser_default();
    percentage.flex_basis = Some(CssLength::Percent(0.25));
    let leaf = super::super::leaf_style(percentage, 80.0, 20.0, 200.0);
    assert_eq!(leaf.flex_basis, taffy::style_helpers::percent(0.25_f32));

    let mut pixels = CssStyle::browser_default();
    pixels.flex_basis = Some(CssLength::Px(24.0));
    pixels.border_width = 1.0;
    pixels.apply("border-style", "solid");
    let leaf = super::super::leaf_style(pixels, 80.0, 20.0, 200.0);
    assert_eq!(leaf.flex_basis, taffy::style_helpers::length(24.0_f32));

    let leaf = super::super::leaf_style(CssStyle::browser_default(), 80.0, 20.0, 200.0);
    assert_eq!(leaf.flex_basis, taffy::style_helpers::auto());
}

#[test]
fn content_box_leaf_does_not_readd_padding_to_initial_or_remeasured_sizes() {
    let mut css = CssStyle::browser_default();
    css.box_sizing = super::super::CssBoxSizing::ContentBox;
    css.width = Some(CssLength::Px(100.0));
    css.height = Some(20.0);
    css.padding_top = 10.0;
    css.padding_right = 10.0;
    css.padding_bottom = 10.0;
    css.padding_left = 10.0;

    let mut leaf = super::super::leaf_style(css.clone(), 120.0, 40.0, 300.0);
    assert_eq!(leaf.size.width, taffy::style_helpers::length(100.0_f32));
    assert_eq!(leaf.size.height, taffy::style_helpers::length(20.0_f32));

    super::super::assign_leaf_height(&mut leaf, &css, 40.0);
    assert_eq!(leaf.size.height, taffy::style_helpers::length(20.0_f32));
    assert_eq!(leaf.min_size.height, taffy::style_helpers::length(20.0_f32));
}

#[test]
fn content_box_leaf_defers_auto_sizes_with_percentage_padding_to_taffy() {
    let mut css = CssStyle::browser_default();
    css.box_sizing = super::super::CssBoxSizing::ContentBox;
    css.taffy_box_overrides.padding = [Some(CssLength::Percent(0.1)); 4];

    let mut leaf = super::super::leaf_style(css.clone(), 160.0, 80.0, 300.0);
    assert_eq!(leaf.size.width, taffy::style_helpers::auto());
    assert_eq!(leaf.size.height, taffy::style_helpers::auto());

    css.padding_top = 30.0;
    css.padding_right = 30.0;
    css.padding_bottom = 30.0;
    css.padding_left = 30.0;
    super::super::assign_leaf_height(&mut leaf, &css, 80.0);
    assert_eq!(leaf.size.height, taffy::style_helpers::length(20.0_f32));
    assert_eq!(leaf.min_size.height, taffy::style_helpers::length(20.0_f32));
}

#[test]
fn border_box_leaf_keeps_measured_outer_sizes() {
    let mut css = CssStyle::browser_default();
    css.box_sizing = super::super::CssBoxSizing::BorderBox;
    css.padding_top = 10.0;
    css.padding_right = 10.0;
    css.padding_bottom = 10.0;
    css.padding_left = 10.0;

    let leaf = super::super::leaf_style(css, 100.0, 20.0, 300.0);
    assert_eq!(leaf.size.width, taffy::style_helpers::length(100.0_f32));
    assert_eq!(leaf.size.height, taffy::style_helpers::length(20.0_f32));
}
