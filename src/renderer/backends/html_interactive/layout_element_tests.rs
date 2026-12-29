const ANCHOR_NODE: u64 = 9;
const ANCHOR_Y: f32 = 12.0;
const ANCHOR_X: f32 = 4.0;
const AVAILABLE_WIDTH: f32 = 80.0;
const EXPECTED_BOTTOM: f32 = 36.0;
const VIEWPORT_WIDTH: u32 = 320;
const VIEWPORT_HEIGHT: u32 = 240;

use super::HtmlLayoutRenderer;
use crate::renderer::backends::html_browser::HtmlBrowserViewport;
use crate::renderer::backends::html_document::HtmlDocumentNode;
use crate::renderer::backends::html_interactive::style::CssStyle;
use crate::renderer::backends::html_interactive::types::{
    DetailsContext, ElementBox, ElementPositioningContext, ElementRenderContext, LayoutContext,
    LayoutResult, UsedBorderBox,
};
use std::collections::HashMap;

const HALF_TURN_DEGREES: f32 = 180.0;
const TEST_BOX_CENTER_X: f32 = 20.0;
const TEST_BOX_CENTER_Y: f32 = 10.0;
const TEST_BOX_WIDTH: f32 = 40.0;
const TEST_BOX_HEIGHT: f32 = 20.0;

#[test]
fn release_flow_siblings_do_not_inherit_clips_or_leave_owner_stacks() {
    let root = sibling_flow_with_inline_child_and_clip();
    let mut renderer = test_renderer();
    let style = CssStyle::browser_default();

    renderer.render_node(&root, 0.0, 0.0, 320.0, &style, DetailsContext::NONE);

    assert!(renderer.ownership.rendering_elements.is_empty());
    assert!(renderer.ownership.inline_fragment_owners.is_empty());
    let sibling = renderer.element_boxes.iter().find(|item| item.node_id == 3);
    assert!(sibling.is_some_and(|item| item.overflow_clips.is_empty()));
}

fn record_interactive_metadata(renderer: &mut HtmlLayoutRenderer) -> usize {
    let attributes = vec![
        ("id".to_string(), "section-link".to_string()),
        ("onclick".to_string(), "activate()".to_string()),
    ];
    let children = vec![HtmlDocumentNode::Text("Open".to_string())];
    let element = ElementRenderContext {
        node_id: ANCHOR_NODE,
        tag: "div",
        attributes: &attributes,
        children: &children,
    };
    let style = CssStyle::from_element("div", &attributes, &CssStyle::browser_default());
    let index = renderer.hit_targets.len();
    renderer.start_click_target(element);
    assert_eq!(renderer.hit_targets.len(), index + 1);
    renderer.record_anchor(element, ANCHOR_Y);
    renderer.finish_click_target(
        index,
        ANCHOR_NODE,
        LayoutContext::new(
            ANCHOR_X,
            ANCHOR_Y,
            AVAILABLE_WIDTH,
            &style,
            DetailsContext::NONE,
        ),
        EXPECTED_BOTTOM,
    );
    index
}

#[test]
fn absolute_target_ignores_overflow_clip_outside_its_containing_block() {
    assert!(
        render_test_layout(&absolute_target_with_unrelated_overflow_clip_nodes()).is_ok_and(
            |layout| {
                element_box_for(&layout, 3).is_some_and(|target| {
                    target.positioning_context
                        == ElementPositioningContext::AbsoluteContainingBlock {
                            owner_node_id: Some(1),
                            viewport_escape: false,
                        }
                        && target.overflow_clips.is_empty()
                })
            }
        )
    );
}

fn render_test_layout(nodes: &[HtmlDocumentNode]) -> Result<LayoutResult, String> {
    HtmlLayoutRenderer::render(
        nodes,
        HtmlBrowserViewport {
            width: VIEWPORT_WIDTH,
            height: VIEWPORT_HEIGHT,
            device_scale_factor: 1.0,
        },
        0.0,
        &HashMap::new(),
        None,
    )
}

fn sibling_flow_with_inline_child_and_clip() -> HtmlDocumentNode {
    styled_element(
        1,
        "position: relative; width: 100px; height: 100px",
        vec![
            styled_element(
                2,
                "width: 80px; height: 20px; overflow: hidden",
                vec![HtmlDocumentNode::Element {
                    node_id: 4,
                    tag: "span".to_string(),
                    attributes: Vec::new(),
                    children: vec![HtmlDocumentNode::Text("inline".to_string())],
                }],
            ),
            styled_element(
                3,
                "position: absolute; top: 0; width: 20px; height: 20px",
                Vec::new(),
            ),
        ],
    )
}

fn absolute_target_with_unrelated_overflow_clip_nodes() -> Vec<HtmlDocumentNode> {
    vec![HtmlDocumentNode::Element {
        node_id: 1,
        tag: "div".to_string(),
        attributes: vec![(
            "style".to_string(),
            "position: relative; width: 100px; height: 100px".to_string(),
        )],
        children: vec![HtmlDocumentNode::Element {
            node_id: 2,
            tag: "div".to_string(),
            attributes: vec![(
                "style".to_string(),
                "width: 20px; height: 20px; overflow: hidden".to_string(),
            )],
            children: vec![HtmlDocumentNode::Element {
                node_id: 3,
                tag: "div".to_string(),
                attributes: vec![(
                    "style".to_string(),
                    "position: absolute; width: 50px; height: 50px".to_string(),
                )],
                children: Vec::new(),
            }],
        }],
    }]
}

fn styled_element(node_id: u64, style: &str, children: Vec<HtmlDocumentNode>) -> HtmlDocumentNode {
    HtmlDocumentNode::Element {
        node_id,
        tag: "div".to_string(),
        attributes: vec![("style".to_string(), style.to_string())],
        children,
    }
}

#[path = "layout_element_box_used_tests.rs"]
mod box_used;
use box_used::test_renderer;

#[path = "layout_element_overflow_target_tests.rs"]
mod overflow_target;
use overflow_target::element_box_for;

#[path = "layout_element_ancestor_box_tests.rs"]
mod ancestor_box;
use ancestor_box::used_border_box;
