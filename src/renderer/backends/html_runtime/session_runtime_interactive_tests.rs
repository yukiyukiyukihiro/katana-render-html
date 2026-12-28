use super::StaticHtmlRuntime;
use crate::renderer::backends::html_document::HtmlDocumentScript;

#[test]
fn inline_scripts_install_body_onload_at_source_order() -> Result<(), String> {
    let scripts = vec![
        HtmlDocumentScript::Source("first()".to_string()),
        HtmlDocumentScript::Source("second()".to_string()),
    ];
    let mut calls = Vec::new();
    StaticHtmlRuntime::run_inline_interactive_scripts(
        "https://example.test/index.html",
        &scripts,
        Some(1),
        Some("onload()"),
        &mut |name, source| {
            calls.push((name.to_string(), source.to_string()));
            Ok(())
        },
    )
    .map_err(test_error)?;
    assert_eq!(
        calls,
        vec![
            ("inline-script".to_string(), "first()".to_string()),
            (
                "krr-html-body-onload".to_string(),
                "\"onload()\"".to_string()
            ),
            ("inline-script".to_string(), "second()".to_string()),
        ]
    );
    Ok(())
}

#[test]
fn lifecycle_scripts_are_dispatched_in_dom_load_order() -> Result<(), String> {
    let mut names = Vec::new();
    StaticHtmlRuntime::run_interactive_lifecycle_scripts(
        "https://example.test/index.html",
        &mut |name, _source| {
            names.push(name.to_string());
            Ok(())
        },
    )
    .map_err(test_error)?;
    assert_eq!(
        names,
        vec![
            "krr-html-dom-content-loaded".to_string(),
            "krr-html-window-load".to_string()
        ]
    );
    Ok(())
}

#[test]
fn javascript_exception_is_logged_and_accepted() {
    use crate::renderer::backends::html_diagnostic_test_support::EventCapture;
    let capture = EventCapture::<ErrorFields>::new(
        |metadata| metadata.is_event() && *metadata.level() == tracing::Level::ERROR,
        true,
    );
    let result = tracing::subscriber::with_default(capture.clone(), || {
        StaticHtmlRuntime::accept_interactive_script_result(
            Err(super::HtmlRuntimeError::JavaScriptException(
                "boom".to_string(),
            )),
            "https://example.test/index.html",
            "inline-script",
        )
    });
    assert!(result.is_ok());
    assert!(capture.events.lock().is_ok_and(|events| {
        events.len() == 1
            && events[0]
                .0
                .as_deref()
                .is_some_and(|error| error.contains("boom"))
    }));
}

use tracing::field::{Field, Visit};

#[derive(Default)]
struct ErrorFields(Option<String>);

impl Visit for ErrorFields {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "error" {
            self.0 = Some(format!("{value:?}"));
        }
    }
}

#[path = "session_runtime_interactive_timer_error_tests.rs"]
mod timer_error;
use timer_error::test_error;
