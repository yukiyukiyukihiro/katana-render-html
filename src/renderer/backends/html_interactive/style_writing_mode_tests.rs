use super::{CssStyle, CssTextOrientation, CssWritingMode};

#[test]
fn supported_writing_mode_and_orientation_values_are_parsed() {
    let mut style = CssStyle::browser_default();
    for (value, expected) in [
        ("horizontal-tb", CssWritingMode::HorizontalTb),
        ("VERTICAL-RL", CssWritingMode::VerticalRl),
        ("vertical-lr", CssWritingMode::VerticalLr),
    ] {
        style.apply("writing-mode", value);
        assert_eq!(style.text_flow.writing_mode, expected);
    }
    for (value, expected) in [
        ("mixed", CssTextOrientation::Mixed),
        ("upright", CssTextOrientation::Upright),
        ("SIDEWAYS", CssTextOrientation::Sideways),
    ] {
        style.apply("text-orientation", value);
        assert_eq!(style.text_flow.orientation, expected);
    }
}

#[test]
fn writing_mode_inherits_and_css_wide_keywords_restore_correct_values() {
    let mut parent = CssStyle::browser_default();
    parent.apply("writing-mode", "vertical-lr");
    parent.apply("text-orientation", "upright");
    let child = CssStyle::from_element("span", &[], &parent);
    assert_eq!(child.text_flow, parent.text_flow);
    let inherited = CssStyle::from_element("span", &[("style".into(), "writing-mode:vertical-rl;writing-mode:inherit;text-orientation:sideways;text-orientation:unset".into())], &parent);
    assert_eq!(inherited.text_flow, parent.text_flow);
    let initial = CssStyle::from_element(
        "span",
        &[(
            "style".into(),
            "writing-mode:initial;text-orientation:initial".into(),
        )],
        &parent,
    );
    assert_eq!(initial.text_flow.writing_mode, CssWritingMode::HorizontalTb);
    assert_eq!(initial.text_flow.orientation, CssTextOrientation::Mixed);
}

#[test]
fn unsupported_values_leave_prior_declarations_intact() {
    let mut style = CssStyle::browser_default();
    style.apply("writing-mode", "vertical-rl");
    style.apply("text-orientation", "upright");
    style.apply("writing-mode", "sideways-rl");
    style.apply("text-orientation", "upright sideways");
    assert_eq!(style.text_flow.writing_mode, CssWritingMode::VerticalRl);
    assert_eq!(style.text_flow.orientation, CssTextOrientation::Upright);
}

#[test]
fn vertical_paragraph_ua_block_margins_preserve_author_physical_margins() {
    let parent = CssStyle::browser_default();
    for mode in ["vertical-rl", "vertical-lr"] {
        let declaration = format!("margin-top:7px;margin-left:3px;writing-mode:{mode}");
        let style = CssStyle::from_element("p", &[("style".into(), declaration)], &parent);
        assert_eq!(style.margin_top, 7.0);
        assert_eq!(style.margin_bottom, 0.0);
        assert_eq!(style.margin_left, 3.0);
        assert_eq!(style.margin_right, style.font_size);
    }
}

#[test]
fn inherited_vertical_mode_and_horizontal_override_choose_ua_margin_axis() {
    let mut parent = CssStyle::browser_default();
    parent.apply("writing-mode", "vertical-rl");
    let vertical = CssStyle::from_element("h1", &[], &parent);
    assert!(vertical.margin_left > 0.0);
    assert_eq!(vertical.margin_top, 0.0);
    let horizontal = CssStyle::from_element(
        "h1",
        &[("style".into(), "writing-mode:horizontal-tb".into())],
        &parent,
    );
    assert_eq!(horizontal.margin_left, 0.0);
    assert!(horizontal.margin_top > 0.0);
}

#[test]
fn text_flow_keywords_ignore_ascii_case_and_leave_other_properties_for_dispatch() {
    let mut parent = CssStyle::browser_default();
    parent.apply("Writing-Mode", " Vertical-RL ");
    parent.apply("Text-Orientation", "\tUPright ");
    let mut child = CssStyle::browser_default();
    let flow = parent.text_flow;
    assert!(child.apply_inherited_text_flow("WRITING-mode", " InHERit ", flow));
    assert!(child.apply_inherited_text_flow("Text-ORIENTATION", " UnSet ", flow));
    assert_eq!(child.text_flow.writing_mode, CssWritingMode::VerticalRl);
    assert_eq!(child.text_flow.orientation, CssTextOrientation::Upright);
    assert!(child.apply_text_flow_declaration("Text-Overflow", " eLLipsis "));
    assert!(child.text_overflow_ellipsis);
    assert!(!child.apply_text_flow_declaration("color", "RED"));
    assert!(!child.apply_inherited_text_flow("color", "inherit", flow));
    assert_eq!(child.text_flow, flow);
}
