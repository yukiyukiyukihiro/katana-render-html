use super::*;

#[test]
fn flow_errors_are_recorded_at_the_container_start() {
    let mut layout_error = None;

    assert_eq!(
        accept_flow_result(&mut layout_error, Err("taffy failed".to_string()), 12.0),
        12.0
    );
    assert_eq!(layout_error, Some("taffy failed".to_string()));
}

#[test]
fn anonymous_vertical_container_paints_without_recording_an_owner_box() {
    const WIDTH: f32 = 100.0;
    let mut renderer = test_renderer();
    let mut style = CssStyle::browser_default();
    style.apply("writing-mode", "vertical-rl");
    let children = [HtmlDocumentNode::Text("縦".into())];
    let bottom =
        renderer.render_container(&children, 0.0, 0.0, WIDTH, &style, DetailsContext::NONE);
    assert!(bottom > 0.0);
    assert!(renderer.svg.contains("縦"));
    assert!(renderer.element_boxes.is_empty());
    assert!(renderer.layout_error.is_none());
}

#[test]
fn premeasured_auto_height_is_consumed_once_by_its_sticky_owner() {
    let mut renderer = test_renderer();
    let style = relative_style();
    renderer.ownership.rendering_elements.push(11);
    let layout = LayoutContext::new(0.0, 0.0, 100.0, &style, DetailsContext::NONE);
    renderer.push_premeasured_auto_container_height(11, &[], layout, &style, 180.0);
    let geometry = container_geometry(0.0, 0.0, 100.0, &style);

    assert_eq!(
        renderer
            .resolve_container_containing_block(&[], &geometry, &style, DetailsContext::NONE)
            .map(|block| block.height),
        Some(180.0)
    );
    assert_eq!(
        renderer
            .resolve_container_containing_block(&[], &geometry, &style, DetailsContext::NONE)
            .map(|block| block.height),
        Some(0.0)
    );

    renderer.pop_premeasured_auto_container_height(11);
    assert_eq!(renderer.ownership.rendering_elements.pop(), Some(11));
}

#[test]
fn premeasured_auto_height_remains_scoped_across_nested_sticky_owners() {
    let mut renderer = test_renderer();
    let style = relative_style();
    let outer_layout = LayoutContext::new(0.0, 0.0, 100.0, &style, DetailsContext::NONE);
    renderer.ownership.rendering_elements.push(1);
    renderer.push_premeasured_auto_container_height(1, &[], outer_layout, &style, 180.0);

    let inner_layout = LayoutContext::new(0.0, 0.0, 40.0, &style, DetailsContext::NONE);
    renderer.ownership.rendering_elements.push(2);
    renderer.push_premeasured_auto_container_height(2, &[], inner_layout, &style, 40.0);
    let inner_geometry = container_geometry(0.0, 0.0, 40.0, &style);
    assert_eq!(
        renderer
            .resolve_container_containing_block(&[], &inner_geometry, &style, DetailsContext::NONE,)
            .map(|block| block.height),
        Some(40.0)
    );
    renderer.pop_premeasured_auto_container_height(2);
    assert_eq!(renderer.ownership.rendering_elements.pop(), Some(2));

    let outer_geometry = container_geometry(0.0, 0.0, 100.0, &style);
    assert_eq!(
        renderer
            .resolve_container_containing_block(&[], &outer_geometry, &style, DetailsContext::NONE,)
            .map(|block| block.height),
        Some(180.0)
    );
    renderer.pop_premeasured_auto_container_height(1);
    assert_eq!(renderer.ownership.rendering_elements.pop(), Some(1));
}

#[test]
fn premeasured_auto_height_does_not_cross_owner_or_width_boundaries() {
    let mut renderer = test_renderer();
    let style = relative_style();
    let layout = LayoutContext::new(0.0, 0.0, 100.0, &style, DetailsContext::NONE);
    renderer.ownership.rendering_elements.push(1);
    renderer.push_premeasured_auto_container_height(1, &[], layout, &style, 180.0);

    renderer.ownership.rendering_elements.push(2);
    let normal_flow_geometry = container_geometry(0.0, 0.0, 100.0, &style);
    assert_containing_block_height(&mut renderer, &normal_flow_geometry, &style, 0.0);
    assert_eq!(renderer.ownership.rendering_elements.pop(), Some(2));

    let other_width = container_geometry(0.0, 0.0, 120.0, &style);
    assert_containing_block_height(&mut renderer, &other_width, &style, 0.0);
    let matching_width = container_geometry(0.0, 0.0, 100.0, &style);
    assert_containing_block_height(&mut renderer, &matching_width, &style, 180.0);
    renderer.pop_premeasured_auto_container_height(1);
    assert_eq!(renderer.ownership.rendering_elements.pop(), Some(1));
}

fn test_renderer() -> HtmlLayoutRenderer {
    const WIDTH: u32 = 320;
    const HEIGHT: u32 = 240;
    HtmlLayoutRenderer::new(
        HtmlBrowserViewport {
            width: WIDTH,
            height: HEIGHT,
            device_scale_factor: 1.0,
        },
        0.0,
        &HashMap::new(),
        None,
    )
}

fn relative_style() -> CssStyle {
    let mut style = CssStyle::browser_default();
    style.apply("position", "relative");
    style
}

fn assert_containing_block_height(
    renderer: &mut HtmlLayoutRenderer,
    geometry: &super::super::ContainerGeometry,
    style: &CssStyle,
    expected: f32,
) {
    assert_eq!(
        renderer
            .resolve_container_containing_block(&[], geometry, style, DetailsContext::NONE)
            .map(|block| block.height),
        Some(expected)
    );
}
