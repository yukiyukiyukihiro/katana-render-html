const CONTAINING_WIDTH: f32 = 200.0;

use super::*;

#[test]
fn auto_height_sticky_clamps_to_its_parent_after_measuring_children() {
    let parent = parent_style();
    let style = sticky_auto_height_style(&parent);
    let children = [HtmlDocumentNode::Element {
        node_id: 2,
        tag: "div".to_string(),
        attributes: vec![("style".to_string(), "height:180px".to_string())],
        children: Vec::new(),
    }];

    for (scroll_y, expected_y) in [(0.0, 0.0), (600.0, 600.0), (720.0, 720.0), (900.0, 720.0)] {
        let mut renderer = renderer(scroll_y);
        let height = renderer.auto_container_outer_height(
            &children,
            LayoutContext::new(0.0, 0.0, 200.0, &parent, DetailsContext::NONE),
            &style,
        );
        renderer.push_containing_block(containing_block(900.0));

        assert_eq!(height, 180.0);
        assert_eq!(
            renderer.sticky_y_with_outer_height(&style, 0.0, height),
            expected_y
        );
    }
}

#[test]
fn sticky_render_keeps_auto_and_explicit_height_in_flow() {
    let parent = parent_style();
    for extra_style in ["", ";height:180px"] {
        let node = HtmlDocumentNode::Element {
            node_id: 1,
            tag: "div".into(),
            attributes: vec![(
                "style".into(),
                format!("position:sticky;top:0;width:100px{extra_style}"),
            )],
            children: vec![HtmlDocumentNode::Element {
                node_id: 2,
                tag: "div".into(),
                attributes: vec![("style".into(), "height:180px".into())],
                children: Vec::new(),
            }],
        };
        let mut renderer = renderer(600.0);
        renderer.push_containing_block(containing_block(900.0));
        let layout = LayoutContext::new(0.0, 0.0, 200.0, &parent, DetailsContext::NONE);
        assert_eq!(
            renderer.render_node_with_layout_context(&node, layout),
            180.0
        );
        assert!(renderer.element_boxes.iter().any(|element| {
            element.node_id == 1 && element.y == 600.0 && element.height == 180.0
        }));
    }
}

#[test]
fn auto_height_sticky_measures_balanced_multicolumn_content() {
    let parent = parent_style();
    let style = CssStyle::from_attributes(
        &[(
            "style".to_string(),
            "position:sticky;top:0;bottom:0;width:200px;column-count:2".to_string(),
        )],
        &parent,
    );
    let children = multicolumn_children();
    let mut renderer = renderer(900.0);
    let height = renderer.auto_container_outer_height(
        &children,
        LayoutContext::new(0.0, 0.0, 200.0, &parent, DetailsContext::NONE),
        &style,
    );
    renderer.push_containing_block(containing_block(1000.0));

    assert_eq!(height, 200.0);
    assert_eq!(
        renderer.sticky_y_with_outer_height(&style, 950.0, height),
        800.0
    );
}

#[test]
fn auto_height_sticky_measurement_uses_the_container_start_for_multicolumn_flow() {
    let parent = parent_style();
    let style = CssStyle::from_attributes(
        &[(
            "style".to_string(),
            "position:sticky;top:0;bottom:0;width:200px;column-count:2".to_string(),
        )],
        &parent,
    );
    let children = multicolumn_children();
    let mut renderer = renderer(0.0);

    let height = renderer.auto_container_outer_height(
        &children,
        LayoutContext::new(0.0, 900.0, 200.0, &parent, DetailsContext::NONE),
        &style,
    );

    assert_eq!(height, 200.0);
}

pub(super) fn parent_style() -> CssStyle {
    CssStyle::from_attributes(
        &[(
            "style".to_string(),
            "position:relative;width:200px;height:900px".to_string(),
        )],
        &CssStyle::browser_default(),
    )
}

pub(super) fn sticky_auto_height_style(parent: &CssStyle) -> CssStyle {
    CssStyle::from_attributes(
        &[(
            "style".to_string(),
            "position:sticky;top:0;bottom:0;width:100px".to_string(),
        )],
        parent,
    )
}

pub(super) fn containing_block(height: f32) -> ContainingBlock {
    ContainingBlock {
        owner_node_id: None,
        x: 0.0,
        y: 0.0,
        width: CONTAINING_WIDTH,
        height,
        establishes_fixed_containing_block: false,
    }
}
