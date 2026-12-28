use super::*;

#[test]
fn disabled_select_is_excluded_from_keyboard_focus_candidates() {
    let nodes = vec![element(
        ROOT_ID,
        "main",
        vec![],
        vec![element(
            DISABLED_SELECT_ID,
            "select",
            vec![("disabled", "")],
            vec![],
        )],
    )];

    let (tab_order, pointer_focusable) = focus_candidates(&nodes);
    assert!(!tab_order.contains(&DISABLED_SELECT_ID));
    assert!(!pointer_focusable.contains(&DISABLED_SELECT_ID));
}

pub(super) fn fixture() -> Vec<HtmlDocumentNode> {
    vec![element(ROOT_ID, "main", vec![], fixture_children())]
}

fn fixture_children() -> Vec<HtmlDocumentNode> {
    vec![
        element(NATURAL_ID, "button", vec![], vec![]),
        element(
            LINK_ID,
            "a",
            vec![("href", "#x"), ("tabindex", SECOND_TAB_INDEX)],
            vec![],
        ),
        element(
            FIRST_ID,
            "button",
            vec![("tabindex", FIRST_TAB_INDEX)],
            vec![],
        ),
        element(
            NEGATIVE_ID,
            "button",
            vec![("tabindex", NEGATIVE_TAB_INDEX)],
            vec![],
        ),
        element(DISABLED_ID, "button", vec![("disabled", "")], vec![]),
        disabled_fieldset(),
        hidden_subtree(),
        details(),
        editable_region(),
    ]
}

fn disabled_fieldset() -> HtmlDocumentNode {
    element(
        FIELDSET_ID,
        "fieldset",
        vec![("disabled", "")],
        vec![
            element(
                LEGEND_ID,
                "legend",
                vec![],
                vec![element(LEGEND_BUTTON_ID, "button", vec![], vec![])],
            ),
            element(FIELDSET_BUTTON_ID, "button", vec![], vec![]),
        ],
    )
}

fn hidden_subtree() -> HtmlDocumentNode {
    element(
        HIDDEN_ID,
        "div",
        vec![("hidden", "")],
        vec![element(HIDDEN_BUTTON_ID, "button", vec![], vec![])],
    )
}

fn details() -> HtmlDocumentNode {
    element(
        DETAILS_ID,
        "details",
        vec![],
        vec![
            element(
                SUMMARY_ID,
                "summary",
                vec![],
                vec![element(SUMMARY_BUTTON_ID, "button", vec![], vec![])],
            ),
            element(CLOSED_DETAILS_BUTTON_ID, "button", vec![], vec![]),
        ],
    )
}

fn editable_region() -> HtmlDocumentNode {
    element(
        EDITABLE_ID,
        "div",
        vec![("contenteditable", "true")],
        vec![
            element(
                NESTED_EDITABLE_ID,
                "div",
                vec![("contenteditable", "true")],
                vec![],
            ),
            element(EDITABLE_BUTTON_ID, "button", vec![], vec![]),
        ],
    )
}

pub(super) fn element(
    node_id: u64,
    tag: &str,
    attributes: Vec<(&str, &str)>,
    children: Vec<HtmlDocumentNode>,
) -> HtmlDocumentNode {
    HtmlDocumentNode::Element {
        node_id,
        tag: tag.to_string(),
        attributes: attributes
            .into_iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
        children,
    }
}
