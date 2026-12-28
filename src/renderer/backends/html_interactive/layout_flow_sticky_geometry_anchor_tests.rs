use super::*;

#[test]
fn sticky_used_geometry_moves_paint_interaction_and_anchor_not_flow_extent() -> Result<(), String> {
    for display in ["block", "flex", "grid"] {
        let mut session = start(display);
        let initial_height = frame(&session)?.content_height;
        let initial_root = element_box(&mut session, "sticky")?;
        let initial_child = element_box(&mut session, "sticky-child")?;
        let child_offset = initial_child.y - initial_root.y;

        for (index, scroll_y) in SCROLL_POSITIONS.into_iter().enumerate() {
            if index > 0 {
                scroll_to(&mut session, scroll_y - SCROLL_POSITIONS[index - 1]);
            }
            assert_sticky_geometry(
                &mut session,
                display,
                scroll_y,
                initial_height,
                initial_root.y,
                child_offset,
            )?;
            assert_static_marker(&session, display, index)?;
        }
    }
    Ok(())
}

fn assert_sticky_geometry(
    session: &mut HtmlInteractiveSession,
    display: &str,
    scroll_y: f32,
    initial_height: f32,
    initial_root_y: f32,
    child_offset: f32,
) -> Result<(), String> {
    assert_sticky_frame(session, display, scroll_y, initial_height)?;
    let root = element_box(session, "sticky")?;
    let child = element_box(session, "sticky-child")?;
    assert_sticky_boxes(
        session,
        display,
        scroll_y,
        initial_root_y,
        child_offset,
        &root,
        &child,
    )?;
    assert_sticky_anchor_and_transform(session, display, scroll_y, &root)
}

fn assert_sticky_frame(
    session: &HtmlInteractiveSession,
    display: &str,
    scroll_y: f32,
    initial_height: f32,
) -> Result<(), String> {
    let current = frame(session)?;
    assert_eq!(current.scroll_y, scroll_y, "{display} scroll position");
    assert_eq!(
        current.content_height, initial_height,
        "{display} sticky paint changed static scroll extent at {scroll_y}"
    );
    assert_eq!(
        pixel(current, 10, VIEWPORT_HEIGHT as usize / 2)?,
        SIDEBAR_COLOR,
        "{display} sticky root left the scrollport at {scroll_y}"
    );
    Ok(())
}

fn assert_sticky_boxes(
    session: &mut HtmlInteractiveSession,
    display: &str,
    scroll_y: f32,
    initial_root_y: f32,
    child_offset: f32,
    root: &ElementBox,
    child: &ElementBox,
) -> Result<(), String> {
    assert_eq!(
        root.y,
        initial_root_y + scroll_y,
        "{display} sticky root ElementBox"
    );
    assert_eq!(
        child.y - root.y,
        child_offset,
        "{display} sticky child did not share its parent's used containing block"
    );
    assert_box_matches_target(root, &hit_target(session, "sticky")?, display, "root");
    assert_box_matches_target(
        child,
        &hit_target(session, "sticky-child")?,
        display,
        "child",
    );
    Ok(())
}

fn assert_sticky_anchor_and_transform(
    session: &mut HtmlInteractiveSession,
    display: &str,
    scroll_y: f32,
    root: &ElementBox,
) -> Result<(), String> {
    let layout = session.layout().map_err(|error| error.to_string())?;
    assert_eq!(
        layout.anchor_positions.get("sticky"),
        Some(&root.y),
        "{display} sticky anchor diverged from ElementBox at {scroll_y}"
    );
    let origin_x = root.x + root.width / 2.0;
    let origin_y = root.y + root.height / 2.0 - scroll_y;
    let expected_transform = format!(r#"rotate(10 {origin_x} {origin_y})"#);
    assert!(
        layout.svg.contains(&expected_transform),
        "{display} sticky transform origin was not projected with the sticky root: {expected_transform}"
    );
    Ok(())
}

fn assert_static_marker(
    session: &HtmlInteractiveSession,
    display: &str,
    index: usize,
) -> Result<(), String> {
    if display == "block" {
        return Ok(());
    }
    assert_eq!(
        pixel(frame(session)?, MARKER_X, 10)?,
        MARKER_COLORS[index],
        "{display} static marker did not move by scroll position"
    );
    Ok(())
}
