const CLIP_HEIGHT: f32 = 38.0;
const CLIP_WIDTH: f32 = 108.0;

use super::*;

#[test]
fn element_boxes_keep_positioning_owner_and_overflow_clip_metadata() {
    assert!(
        render_test_layout(&positioned_overflow_nodes())
            .is_ok_and(|layout| positioned_overflow_target_matches(&layout))
    );
    assert!(
        render_test_layout(&[]).is_ok_and(|layout| !positioned_overflow_target_matches(&layout))
    );
}

fn positioned_overflow_target_matches(layout: &LayoutResult) -> bool {
    let Some(target) = element_box_for(layout, 2) else {
        return false;
    };

    target.positioning_context
        == ElementPositioningContext::AbsoluteContainingBlock {
            owner_node_id: Some(1),
            viewport_escape: false,
        }
        && target.overflow_clips.len() == 1
        && target.overflow_clips[0].owner_node_id == 1
        && target.overflow_clips[0].height == CLIP_HEIGHT
        && target.overflow_clips[0].x == 2.0
        && target.overflow_clips[0].y == 2.0
        && target.overflow_clips[0].width == CLIP_WIDTH
}

#[test]
fn absolute_target_keeps_containing_block_and_outer_ancestor_overflow_clips() {
    assert!(
        render_test_layout(&absolute_target_with_containing_block_ancestor_overflow_clips())
            .is_ok_and(|layout| absolute_target_clip_owners_match(&layout, 4, 2, &[2, 1]))
    );
    assert!(
        render_test_layout(&absolute_target_with_containing_block_ancestor_overflow_clips())
            .is_ok_and(|layout| !absolute_target_clip_owners_match(&layout, 4, 2, &[1]))
    );
    assert!(
        render_test_layout(&absolute_target_with_containing_block_ancestor_overflow_clips())
            .is_ok_and(|layout| !absolute_target_clip_owners_match(&layout, 4, 2, &[99, 1]))
    );
    assert!(
        render_test_layout(&[]).is_ok_and(|layout| !absolute_target_clip_owners_match(
            &layout,
            4,
            2,
            &[2, 1]
        ))
    );
}

pub(super) fn element_box_for(layout: &LayoutResult, node_id: u64) -> Option<&ElementBox> {
    layout
        .element_boxes
        .iter()
        .find(|element_box| element_box.node_id == node_id)
}

fn positioned_overflow_nodes() -> Vec<HtmlDocumentNode> {
    vec![HtmlDocumentNode::Element {
        node_id: 1,
        tag: "div".to_string(),
        attributes: vec![(
            "style".to_string(),
            "position: relative; width: 100px; height: 30px; border: 2px solid #000; padding: 4px; overflow: hidden".to_string(),
        )],
        children: vec![HtmlDocumentNode::Element {
            node_id: 2,
            tag: "div".to_string(),
            attributes: vec![(
                "style".to_string(),
                "position: absolute; top: 0; width: 20px; height: 50px".to_string(),
            )],
            children: Vec::new(),
        }],
    }]
}

fn absolute_target_with_containing_block_ancestor_overflow_clips() -> Vec<HtmlDocumentNode> {
    vec![styled_element(
        1,
        "width: 100px; height: 100px; overflow: hidden",
        vec![styled_element(
            2,
            "position: relative; width: 80px; height: 80px; overflow: hidden",
            vec![styled_element(
                3,
                "width: 40px; height: 40px; overflow: hidden",
                vec![styled_element(
                    4,
                    "position: absolute; width: 120px; height: 120px",
                    Vec::new(),
                )],
            )],
        )],
    )]
}

fn absolute_target_clip_owners_match(
    layout: &LayoutResult,
    target_node_id: u64,
    containing_block_node_id: u64,
    owner_node_ids: &[u64],
) -> bool {
    let Some(target) = element_box_for(layout, target_node_id) else {
        return false;
    };

    target.positioning_context
        == ElementPositioningContext::AbsoluteContainingBlock {
            owner_node_id: Some(containing_block_node_id),
            viewport_escape: false,
        }
        && overflow_clip_owner_ids_match(&target.overflow_clips, owner_node_ids)
}

fn overflow_clip_owner_ids_match(
    clips: &[crate::renderer::backends::html_interactive::types::OverflowClip],
    owner_node_ids: &[u64],
) -> bool {
    if clips.len() != owner_node_ids.len() {
        return false;
    }
    for (clip, owner_node_id) in clips.iter().zip(owner_node_ids) {
        if clip.owner_node_id != *owner_node_id {
            return false;
        }
    }
    true
}
