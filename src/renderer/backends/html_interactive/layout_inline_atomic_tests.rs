use super::{CssStyle, HtmlDocumentNode, replaced_control_height};

#[test]
fn input_replaced_control_uses_its_outer_height_for_baseline_alignment() {
    let node = HtmlDocumentNode::Element {
        node_id: 1,
        tag: "input".to_string(),
        attributes: Vec::new(),
        children: Vec::new(),
    };
    assert_eq!(
        super::input_style(&node, &CssStyle::browser_default())
            .as_ref()
            .map(replaced_control_height),
        Some(21.0)
    );
}
