use super::*;
fn node(style: &str, text: &str) -> HtmlDocumentNode {
    HtmlDocumentNode::Element {
        node_id: 1,
        tag: "span".into(),
        attributes: vec![("style".into(), style.into())],
        children: vec![HtmlDocumentNode::Text(text.into())],
    }
}
fn style(value: &str) -> CssStyle {
    CssStyle::from_attributes(
        &[("style".into(), value.into())],
        &CssStyle::browser_default(),
    )
}
#[test]
fn unicode_nowrap_and_out_of_flow_are_measured_or_excluded() {
    let normal = positioned_intrinsic_widths(&[node("", "日本語 abcdef")], &style(""));
    let nowrap = positioned_intrinsic_widths(
        &[node("white-space:nowrap", "日本語 abcdef")],
        &style("white-space:nowrap"),
    );
    let oof = positioned_intrinsic_widths(&[node("position:absolute", "ignored")], &style(""));
    assert!(normal.is_some_and(|v| v.max_content >= v.min_content));
    assert!(nowrap.is_some_and(|v| v.min_content == v.max_content));
    assert_eq!(
        oof,
        Some(PositionedIntrinsicWidths {
            min_content: 0.0,
            max_content: 0.0
        })
    );
}
#[test]
fn percentage_and_non_normal_white_space_are_rejected() {
    assert!(positioned_intrinsic_widths(&[node("padding:10%", "x")], &style("")).is_none());
    assert!(positioned_intrinsic_widths(&[node("margin:10%", "x")], &style("")).is_none());
    assert!(positioned_intrinsic_widths(&[node("white-space:pre", "x")], &style("")).is_none());
    assert!(positioned_intrinsic_widths(&[node("width:min-content", "x")], &style("")).is_none());
}

#[test]
fn unsupported_nested_control_rejects_ancestor_intrinsic_measurement() {
    let children = [HtmlDocumentNode::Element {
        node_id: 1,
        tag: "span".into(),
        attributes: Vec::new(),
        children: vec![HtmlDocumentNode::Element {
            node_id: 2,
            tag: "button".into(),
            attributes: Vec::new(),
            children: vec![HtmlDocumentNode::Text("Continue".into())],
        }],
    }];
    assert!(positioned_intrinsic_widths(&children, &style("")).is_none());
}

#[test]
fn inline_boundary_whitespace_contributes_once_to_max_content() {
    let inherited = style("");
    let (expected, no_space, space) = inline_boundary_metrics(&inherited);
    for (name, children) in [
        ("trailing-span", vec![node("", "A "), node("", "B")]),
        (
            "text-node",
            vec![
                node("", "A"),
                HtmlDocumentNode::Text(" \n".into()),
                node("", "B"),
            ],
        ),
    ] {
        assert_inline_boundary_width(name, &children, &inherited, expected, no_space, space);
    }
}

#[test]
fn nowrap_boundary_spaces_contribute_to_both_intrinsic_widths() {
    let inherited = style("white-space:nowrap");
    let children = [
        node("white-space:nowrap", "A "),
        node("white-space:nowrap", "B"),
    ];
    let (expected, _, _) = inline_boundary_metrics(&inherited);
    assert!(
        positioned_intrinsic_widths(&children, &inherited).is_some_and(|widths| {
            (widths.min_content - expected).abs() <= f32::EPSILON
                && (widths.max_content - expected).abs() <= f32::EPSILON
        })
    );
}

fn inline_boundary_metrics(style: &CssStyle) -> (f32, f32, f32) {
    let first = InlineMeasurement::text_width("A", style);
    let space = InlineMeasurement::text_width(" ", style);
    let second = InlineMeasurement::text_width("B", style);
    (first + space + second, first + second, space)
}

fn assert_inline_boundary_width(
    name: &str,
    children: &[HtmlDocumentNode],
    style: &CssStyle,
    expected: f32,
    no_space: f32,
    space: f32,
) {
    assert!(
        positioned_intrinsic_widths(children, style).is_some_and(|widths| {
            (widths.max_content - expected).abs() <= f32::EPSILON
                && widths.max_content > no_space
                && widths.max_content < expected + space
        }),
        "ordinary inline boundary whitespace must be supported: {name}"
    );
}

#[test]
fn child_white_space_override_is_rejected_when_parent_nowrap() {
    assert!(
        positioned_intrinsic_widths(
            &[node("white-space:normal", "A B")],
            &style("white-space:nowrap")
        )
        .is_none()
    );
}

#[test]
fn japanese_min_content_uses_css_line_break_opportunities() {
    let widths =
        positioned_intrinsic_widths(&[HtmlDocumentNode::Text("日本語".into())], &style(""));
    assert!(widths.is_some_and(|widths| widths.min_content < widths.max_content));
}

#[test]
fn target_and_inherited_text_wrap_provenance_are_rejected() {
    let children = [HtmlDocumentNode::Text("x".into())];
    assert!(positioned_intrinsic_widths(&children, &style("white-space:pre-wrap")).is_none());
    assert!(positioned_intrinsic_widths(&children, &style("text-wrap:balance")).is_none());

    let ancestor = style("text-wrap-mode:nowrap");
    let target = CssStyle::from_element("span", &[], &ancestor);
    assert!(positioned_intrinsic_widths(&children, &target).is_none());
}

#[test]
fn nowrap_inline_run_uses_max_content_and_child_margins() {
    let children = [
        node("margin-left:3px;margin-right:5px", "abc"),
        node("margin-left:7px", "def"),
    ];
    let widths = positioned_intrinsic_widths(&children, &style("white-space:nowrap"));
    assert!(widths.is_some_and(|value| value.min_content == value.max_content));
    assert!(widths.is_some_and(|value| value.max_content >= 15.0));
}
