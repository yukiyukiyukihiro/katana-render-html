use super::{DomValue, HtmlDomBridgeState, assert_dom_undefined};
use crate::renderer::backends::html_document::HtmlDocument;

#[test]
fn active_element_falls_back_to_body_after_real_rcdom_remove() -> Result<(), String> {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse(
        "<body><button id=target>Target</button></body>",
    ));
    let target = element_id(&state, "target")?;
    assert_connected(&state, &target, "1");
    assert_dom_undefined(state.mutate_tree("remove", std::slice::from_ref(&target)));
    assert_connected(&state, &target, "0");
    assert_connected(&state, "999", "0");
    assert_connected(&state, &(u64::MAX.to_string() + "0"), "0");
    Ok(())
}

#[test]
fn select_value_setter_tracks_selection_and_invalidates_empty_override() -> Result<(), String> {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse(
        "<select id=choice><option value=first>First</option><option value=second>Second</option></select>",
    ));
    let select = element_id(&state, "choice")?;
    assert_initial_selection(&state, &select);
    assert_empty_override(&state, &select);
    replace_options_and_check_selection(&state, &select)?;
    Ok(())
}

fn assert_initial_selection(state: &HtmlDomBridgeState, select: &str) {
    assert_lookup_string(state, "value", select, "first");
    assert_dom_undefined(
        state.dispatch("setSelectValue", &[select.to_owned(), "second".to_owned()]),
    );
    assert_lookup_string(state, "value", select, "second");
}

fn assert_empty_override(state: &HtmlDomBridgeState, select: &str) {
    assert_dom_undefined(
        state.dispatch("setSelectValue", &[select.to_owned(), "missing".to_owned()]),
    );
    assert_lookup_string(state, "value", select, "");
}

fn replace_options_and_check_selection(
    state: &HtmlDomBridgeState,
    select: &str,
) -> Result<(), String> {
    assert_dom_undefined(state.mutate_content(
        "setInnerHTML",
        &[
            select.to_owned(),
            "<option value=next>Next</option>".to_owned(),
        ],
    ));
    assert_lookup_string(state, "value", select, "next");
    assert_selected_attribute_after_empty_override(state, select)?;
    Ok(())
}

fn assert_selected_attribute_after_empty_override(
    state: &HtmlDomBridgeState,
    select: &str,
) -> Result<(), String> {
    assert_dom_undefined(
        state.dispatch("setSelectValue", &[select.to_owned(), "missing".to_owned()]),
    );
    let option = state
        .document
        .borrow_mut()
        .query_selector("option")
        .map(|option| option.to_string())
        .ok_or("replacement option exists")?;
    assert_dom_undefined(state.set_attribute(
        "setAttribute",
        &[option, "selected".to_owned(), String::new()],
    ));
    assert_lookup_string(state, "value", select, "next");
    Ok(())
}

#[path = "dom_state_lookup_property_values_element_tests.rs"]
mod values_element;
use values_element::{assert_connected, assert_lookup_string, element_id};
