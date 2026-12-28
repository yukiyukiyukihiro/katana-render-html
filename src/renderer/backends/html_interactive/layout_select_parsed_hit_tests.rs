use super::*;

fn parsed_select_session() -> Result<HtmlInteractiveSession, String> {
    let source = HtmlBrowserSource::new(
        r#"<style>html,body{margin:0}</style>
<select id=explicit style="box-sizing:border-box;width:180px;height:44px">
  <optgroup label=Group><option>fallback</option><option selected>chosen</option></optgroup>
</select>
<select id=default><option>fallback</option><option>other</option></select>
<select id=empty style="box-sizing:border-box;width:80px"></select>"#,
        "https://example.test/select.html",
    )
    .map_err(test_error)?;
    let viewport =
        HtmlBrowserViewport::new(SELECT_VIEWPORT_WIDTH, SELECT_VIEWPORT_HEIGHT, DEVICE_SCALE)
            .map_err(test_error)?;
    HtmlInteractiveSession::start(source, viewport).map_err(test_error)
}

fn select_node_id(session: &mut HtmlInteractiveSession, id: &str) -> Result<u64, String> {
    session
        .runtime
        .node_for_element_id(id)
        .map(|node| node.0)
        .ok_or(format!("{id} select node is missing"))
}

fn select_box(
    session: &HtmlInteractiveSession,
    id: u64,
) -> Result<&super::super::super::types::ElementBox, String> {
    session
        .element_boxes
        .iter()
        .find(|element| element.node_id == id)
        .ok_or(format!("select box {id} is missing"))
}

fn assert_hit_geometry(
    target: &super::super::super::types::HitTarget,
    element: &super::super::super::types::ElementBox,
) {
    assert_eq!(
        (target.x, target.y, target.width, target.height),
        (element.x, element.y, element.width, element.height)
    );
}

#[test]
fn parsed_select_layout_preserves_explicit_size_nested_selection_and_hit_bounds()
-> Result<(), String> {
    let mut session = parsed_select_session()?;
    let layout = session.layout().map_err(test_error)?;
    let explicit_id = select_node_id(&mut session, "explicit")?;
    let default_id = select_node_id(&mut session, "default")?;
    let explicit = select_box(&session, explicit_id)?;
    let fallback = select_box(&session, default_id)?;
    assert_eq!(
        (explicit.width, explicit.height),
        (EXPLICIT_SELECT_WIDTH, EXPLICIT_SELECT_HEIGHT)
    );
    assert_ne!(fallback.width, explicit.width);
    assert_ne!(fallback.height, explicit.height);
    assert!(layout.svg.contains(">chosen</text>"), "{}", layout.svg);
    assert!(layout.svg.contains(">fallback</text>"), "{}", layout.svg);
    let explicit_target = layout
        .hit_targets
        .iter()
        .find(|target| target.node_id == explicit_id)
        .ok_or("explicit select hit target is missing".to_string())?;
    assert_hit_geometry(explicit_target, explicit);
    assert!(explicit_target.width > fallback.width);
    Ok(())
}

#[test]
fn select_arrow_moves_with_both_viewport_scroll_axes() -> Result<(), String> {
    let mut session = parsed_select_session()?;
    let unscrolled = session.layout().map_err(test_error)?;
    assert!(
        unscrolled
            .svg
            .contains(r#"<path d="M 169 19.5 l 4 4 l 4 -4""#)
    );
    session.scroll_geometry.scroll_x = SCROLL_X;
    session.scroll_geometry.scroll_y = SCROLL_Y;
    let scrolled = session.layout().map_err(test_error)?;
    assert!(scrolled.svg.contains(r#"<path d="M 150 7.5 l 4 4 l 4 -4""#));
    Ok(())
}

pub(super) fn select_dimensions(
    session: &mut HtmlInteractiveSession,
    id: &str,
) -> Result<(f32, f32), String> {
    let node_id = select_node_id(session, id)?;
    let element = select_box(session, node_id)?;
    Ok((element.width, element.height))
}

#[test]
fn parsed_empty_select_keeps_click_geometry_without_a_label() -> Result<(), String> {
    const EXPECTED_LABELS: usize = 2;
    let mut session = parsed_select_session()?;
    let layout = session.layout().map_err(test_error)?;
    let id = select_node_id(&mut session, "empty")?;
    let element = select_box(&session, id)?;
    let target = layout
        .hit_targets
        .iter()
        .find(|target| target.node_id == id)
        .ok_or("empty select hit target is missing")?;
    assert_eq!(
        (element.width, element.height),
        (EMPTY_SELECT_WIDTH, SELECT_HEIGHT)
    );
    assert_hit_geometry(target, element);
    assert_eq!(layout.svg.matches("</text>").count(), EXPECTED_LABELS);
    Ok(())
}

#[test]
fn test_error_preserves_real_invalid_viewport() -> Result<(), String> {
    super::super::super::tests::assert_invalid_viewport_error()
}

#[test]
fn select_helpers_report_missing_nodes_and_boxes() -> Result<(), String> {
    let mut session = parsed_select_session()?;
    assert_eq!(
        select_node_id(&mut session, "absent").err(),
        Some("absent select node is missing".to_string())
    );
    let node = select_node_id(&mut session, "explicit")?;
    session.element_boxes.clear();
    assert_eq!(
        select_box(&session, node).err(),
        Some(format!("select box {node} is missing"))
    );
    Ok(())
}
