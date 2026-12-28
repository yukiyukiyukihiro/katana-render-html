use super::*;

#[test]
fn dom_property_getters_match_html_and_foreign_element_semantics() -> Result<(), String> {
    let state = property_fixture();
    assert_element_names(&state)?;
    assert_form_values(&state)?;
    assert_hidden_values(&state)?;
    Ok(())
}

fn property_fixture() -> HtmlDomBridgeState {
    HtmlDomBridgeState::new(HtmlDocument::parse(
        "<div id=plain><input id=text value='typed'><input id=check type=checkbox><input id=radio type=radio><button id=action value=run>Run</button><textarea id=area>note</textarea><select id=selected><option id=first-option value=first>First</option><option value=chosen selected>Chosen</option></select><select id=default><option>Default text</option><option value=other>Other</option></select><select id=empty></select><span id=concealed hidden></span><svg><linearGradient id=gradient></linearGradient></svg></div>",
    ))
}

pub(super) fn element_id(state: &HtmlDomBridgeState, id: &str) -> Result<String, String> {
    state
        .document
        .borrow_mut()
        .get_element_by_id(id)
        .map(|node| node.to_string())
        .ok_or_else(|| format!("fixture node {id} exists"))
}

fn assert_element_names(state: &HtmlDomBridgeState) -> Result<(), String> {
    assert_lookup_string(state, "tagName", &element_id(state, "plain")?, "DIV");
    assert_lookup_string(
        state,
        "tagName",
        &element_id(state, "gradient")?,
        "linearGradient",
    );
    Ok(())
}

fn assert_form_values(state: &HtmlDomBridgeState) -> Result<(), String> {
    assert!(matches!(
        state.lookup("value", &[element_id(state, "plain")?]),
        Ok(DomValue::Undefined)
    ));
    assert_text_input_values(state)?;
    assert_select_values(state)?;
    assert_additional_form_values(state)
}

fn assert_additional_form_values(state: &HtmlDomBridgeState) -> Result<(), String> {
    assert_lookup_string(state, "value", &element_id(state, "radio")?, "on");
    assert_lookup_string(state, "value", &element_id(state, "action")?, "run");
    assert_lookup_string(state, "value", &element_id(state, "first-option")?, "first");
    assert!(matches!(
        state.lookup("value", &[element_id(state, "gradient")?]),
        Ok(DomValue::Undefined)
    ));
    Ok(())
}

fn assert_text_input_values(state: &HtmlDomBridgeState) -> Result<(), String> {
    assert_lookup_string(state, "value", &element_id(state, "text")?, "typed");
    assert_lookup_string(state, "value", &element_id(state, "check")?, "on");
    assert_lookup_string(state, "value", &element_id(state, "area")?, "note");
    Ok(())
}

fn assert_select_values(state: &HtmlDomBridgeState) -> Result<(), String> {
    assert_lookup_string(state, "value", &element_id(state, "selected")?, "chosen");
    assert_lookup_string(
        state,
        "value",
        &element_id(state, "default")?,
        "Default text",
    );
    assert_lookup_string(state, "value", &element_id(state, "empty")?, "");
    Ok(())
}

fn assert_hidden_values(state: &HtmlDomBridgeState) -> Result<(), String> {
    assert_lookup_string(state, "hidden", &element_id(state, "concealed")?, "1");
    assert_lookup_string(state, "hidden", &element_id(state, "plain")?, "0");
    assert!(matches!(
        state.lookup("hidden", &[element_id(state, "gradient")?]),
        Ok(DomValue::Undefined)
    ));
    Ok(())
}

pub(super) fn assert_connected(state: &HtmlDomBridgeState, target: &str, expected: &str) {
    assert_lookup_string(state, "isConnected", target, expected);
}

pub(super) fn assert_lookup_string(
    state: &HtmlDomBridgeState,
    operation: &str,
    target: &str,
    expected: &str,
) {
    assert!(matches!(
        state.lookup(operation, &[target.to_owned()]),
        Ok(DomValue::String(value)) if value == expected
    ));
}

#[test]
fn select_value_dispatch_reaches_optgroup_options_and_rejects_non_select() -> Result<(), String> {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse(
        "<div id=plain><select id=choice><option value=outside>Outside</option><optgroup label=Group><option value=inside>Inside</option></optgroup></select></div>",
    ));
    let select = element_id(&state, "choice")?;
    assert_lookup_string(&state, "value", &select, "outside");
    assert_dom_undefined(state.dispatch("setSelectValue", &[select.clone(), "inside".to_owned()]));
    assert_lookup_string(&state, "value", &select, "inside");
    assert_eq!(
        state
            .dispatch(
                "setSelectValue",
                &[element_id(&state, "plain")?, "inside".to_owned()],
            )
            .err()
            .as_deref(),
        Some("select value target is not an HTML select")
    );
    Ok(())
}

#[test]
fn text_control_dispatch_updates_value_without_changing_default_text() -> Result<(), String> {
    let state = HtmlDomBridgeState::new(HtmlDocument::parse(
        "<textarea id=field>original</textarea>",
    ));
    let node = element_id(&state, "field")?;
    assert_dom_undefined(
        state.dispatch("setTextControlValue", &[node.clone(), "edited".to_owned()]),
    );
    assert_lookup_string(&state, "value", &node, "edited");
    assert_lookup_string(&state, "textContent", &node, "original");
    assert_eq!(
        state
            .dispatch("unrecognizedOperation", &[])
            .err()
            .as_deref(),
        Some("unsupported DOM operation: unrecognizedOperation")
    );
    Ok(())
}
