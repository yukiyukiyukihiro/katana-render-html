use super::*;

#[test]
fn missing_dom_state_error_preserves_contract_message() {
    assert_eq!(MISSING_DOM_STATE_ERROR, "HTML DOM state is unavailable");
}

#[test]
fn dom_callback_stores_unsupported_operation_error() -> Result<(), String> {
    let error = with_v8_context!(
        isolate,
        scope,
        [let state = HtmlDomBridgeState::new(HtmlDocument::parse("<button id=action>Run</button>"));],
        [isolate.set_slot(state);],
        {
            let (returned_undefined, exception_name) =
                call_unsupported_dom_callback(scope)?;
            let error = scope
                .get_slot::<HtmlDomBridgeState>()
                .and_then(|state| state.error.borrow().clone());
            let runtime_error = check_bridge_error(scope);
            Ok::<_, String>((returned_undefined, exception_name, error, runtime_error))
        }
    );
    let (returned_undefined, exception_name, error, runtime_error) = error?;
    assert_unsupported_operation_error(returned_undefined, exception_name, error, runtime_error);
    Ok(())
}

#[test]
fn dom_callback_without_state_returns_undefined() -> Result<(), String> {
    with_v8_context!(isolate, scope, [], [], {
        let (returned_undefined, exception_name) = call_unsupported_dom_callback(scope)?;
        assert!(returned_undefined);
        assert_eq!(exception_name, None);
    });
    Ok(())
}

#[test]
fn callback_operation_and_argument_coercion_stay_in_javascript_budget() -> Result<(), String> {
    for expression in [
        "__krr_dom({toString(){active = __krr_host_active(); return 'unsupported';}})",
        "__krr_dom('unsupported', {toString(){active = __krr_host_active(); return 'arg';}})",
    ] {
        assert_callback_coercion(expression, false)?;
    }
    Ok(())
}

#[test]
fn invalid_native_marker_does_not_consume_the_pending_dom_error() -> Result<(), String> {
    with_v8_context!(
        isolate,
        scope,
        [],
        [isolate.set_slot(HtmlDomBridgeState::new(HtmlDocument::parse("<p>Test</p>")));],
        {
            install_dom_bridge(scope, "about:blank").map_err(|error| error.to_string())?;
            let error = evaluate_value(
                scope,
                "capture-native-marker",
                "try { __krr_dom('unsupported'); } catch (error) { globalThis.savedError = error; } savedError;",
            )
            .map_err(|error| error.to_string())?;
            let object = v8::Local::<v8::Object>::try_from(error)
                .map_err(|_| "native exception is not an object")?;
            let key = super::super::native_dom_error_key(scope).ok_or("native marker key missing")?;
            let invalid = v8::Boolean::new(scope, true);
            assert_eq!(object.set_private(scope, key, invalid.into()), Some(true));

            let error = evaluate_value(scope, "throw-invalid-native-marker", "throw savedError;");
            assert!(matches!(error, Err(HtmlRuntimeError::JavaScriptException(_))));
            assert!(matches!(check_bridge_error(scope), Err(HtmlRuntimeError::DomBridge(_))));
            Ok(())
        }
    )
}

#[test]
fn rethrown_native_error_after_bridge_error_is_consumed_remains_javascript()
-> Result<(), HtmlRuntimeError> {
    with_v8_context!(
        isolate,
        scope,
        [],
        [isolate.set_slot(HtmlDomBridgeState::new(HtmlDocument::parse("<p>Test</p>")));],
        {
            install_dom_bridge(scope, "about:blank")?;
            evaluate_value(
                scope,
                "capture-native-error",
                "globalThis.savedError = undefined; try { __krr_dom('unsupported'); } catch (error) { savedError = error; }",
            )?;
            assert!(matches!(
                check_bridge_error(scope),
                Err(HtmlRuntimeError::DomBridge(message))
                    if message == "unsupported DOM operation: unsupported"
            ));
            let result = evaluate_value(scope, "rethrow-consumed-error", "throw savedError;");
            assert!(matches!(
                result,
                Err(HtmlRuntimeError::JavaScriptException(message))
                    if message.contains("unsupported DOM operation: unsupported")
            ));
            assert!(check_bridge_error(scope).is_ok());
            Ok(())
        },
    )
}

#[test]
fn callback_coercion_cannot_use_host_timeout_allowance() -> Result<(), String> {
    for expression in [
        "__krr_dom({toString(){const end = Date.now() + 750; while(Date.now() < end) {} return 'unsupported';}})",
        "__krr_dom('unsupported', {toString(){const end = Date.now() + 750; while(Date.now() < end) {} return 'arg';}})",
    ] {
        assert_callback_coercion(expression, true)?;
    }
    Ok(())
}
