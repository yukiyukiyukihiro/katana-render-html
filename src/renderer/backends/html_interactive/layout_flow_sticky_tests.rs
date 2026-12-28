use crate::renderer::backends::html_interactive::{HtmlInteractiveSession, types::ElementBox};

#[path = "layout_flow_sticky_support.rs"]
mod support;

use support::{
    assert_box_matches_target, click, element_box, frame, hit_target, pixel, scroll_to, start,
    start_long_sticky,
};

const VIEWPORT_HEIGHT: u32 = 900;
const RGBA_CHANNEL_COUNT: usize = 4;
const SIDEBAR_COLOR: [u8; RGBA_CHANNEL_COUNT] = [15, 23, 42, 255];
const MARKER_COLORS: [[u8; RGBA_CHANNEL_COUNT]; 3] =
    [[255, 0, 0, 255], [0, 128, 0, 255], [0, 0, 255, 255]];
const SCROLL_POSITIONS: [f32; 3] = [0.0, 720.0, 2518.0];
const SCROLL_END: f32 = VIEWPORT_HEIGHT as f32;
const MARKER_X: usize = 240;

#[test]
fn sticky_root_and_child_receive_pointer_input_after_scroll() -> Result<(), String> {
    for display in ["block", "flex", "grid"] {
        let mut root_session = start(display);
        scroll_to(&mut root_session, SCROLL_POSITIONS[1]);
        click(&mut root_session, "sticky")?;
        assert!(
            root_session
                .runtime
                .node_for_element_id("sticky-root-clicked")
                .is_some(),
            "{display} sticky root did not receive a viewport pointer after scroll"
        );

        let mut child_session = start(display);
        scroll_to(&mut child_session, SCROLL_POSITIONS[2]);
        click(&mut child_session, "sticky-child")?;
        assert!(
            child_session
                .runtime
                .node_for_element_id("sticky-child-clicked")
                .is_some(),
            "{display} sticky child did not receive a viewport pointer after scroll"
        );
    }
    Ok(())
}

#[test]
fn long_sticky_uses_static_flow_extent_after_scroll() -> Result<(), String> {
    for display in ["flex", "grid"] {
        assert_long_sticky_extent(display, "top:0;height:1000px", SCROLL_END)?;
        assert_long_sticky_extent(display, "top:100px;height:850px", 1000.0)?;
    }
    Ok(())
}

fn assert_long_sticky_extent(
    display: &str,
    sticky_rule: &str,
    expected_root_y: f32,
) -> Result<(), String> {
    let mut session = start_long_sticky(display, sticky_rule);
    assert_eq!(
        frame(&session)?.content_height,
        1800.0,
        "{display} initial extent"
    );
    scroll_to(&mut session, SCROLL_END);
    assert_eq!(
        frame(&session)?.scroll_y,
        SCROLL_END,
        "{display} scroll end"
    );
    assert_eq!(
        frame(&session)?.content_height,
        1800.0,
        "{display} sticky changed extent"
    );
    let root = element_box(&mut session, "sticky")?;
    assert_eq!(root.y, expected_root_y, "{display} sticky paint position");
    assert_long_sticky_hit_targets(&mut session, display)
}

fn assert_long_sticky_hit_targets(
    session: &mut HtmlInteractiveSession,
    display: &str,
) -> Result<(), String> {
    let expected = [
        ("sticky", "sticky-root-clicked", "root"),
        ("sticky-child", "sticky-child-clicked", "child"),
    ];
    for (id, _, name) in expected {
        let bounds = element_box(session, id)?;
        assert_box_matches_target(&bounds, &hit_target(session, id)?, display, name);
    }
    for (id, clicked, _) in expected {
        click(session, id)?;
        assert!(session.runtime.node_for_element_id(clicked).is_some());
    }
    Ok(())
}

#[path = "layout_flow_sticky_geometry_anchor_tests.rs"]
mod geometry_anchor;
