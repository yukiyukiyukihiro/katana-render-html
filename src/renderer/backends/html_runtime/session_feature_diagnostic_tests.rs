use super::{StaticHtmlRuntime, StaticHtmlRuntimeSession};
use crate::renderer::backends::html_browser::HtmlBrowserSource;
use crate::renderer::backends::html_runtime::evaluation::evaluate_value;
use crate::renderer::backends::html_runtime::types::HtmlRuntimeError;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};

impl StaticHtmlRuntimeSession {
    pub(crate) fn query_feature_node(
        &mut self,
        selector: &str,
    ) -> Option<crate::renderer::backends::html_runtime::types::HtmlNodeId> {
        self.dom_document()
            .ok()?
            .borrow_mut()
            .query_selector(selector)
            .map(crate::renderer::backends::html_runtime::types::HtmlNodeId)
    }

    pub(crate) fn observe_feature_state(
        &mut self,
        expression: &str,
    ) -> Result<serde_json::Value, String> {
        let (isolate, context) = self.observation_context()?;
        v8::scope!(let handle_scope, isolate);
        let context = v8::Local::new(handle_scope, context);
        let context_scope = &mut v8::ContextScope::new(handle_scope, context);
        v8::tc_scope!(let scope, &mut **context_scope);
        let code = format!("JSON.stringify(({expression}))");
        let result = evaluate_value(scope, "krr-feature-state-observation", &code)
            .map_err(|error: HtmlRuntimeError| error.to_string())?;
        let value = result.to_string(scope).ok_or("state is not serializable")?;
        serde_json::from_str(&value.to_rust_string_lossy(scope)).map_err(test_error)
    }

    fn observation_context(
        &mut self,
    ) -> Result<(&mut v8::OwnedIsolate, &v8::Global<v8::Context>), String> {
        if let Some(state) = &mut self.scriptless {
            return state.observer.prepare(&state.document);
        }
        let isolate = self.isolate.as_mut().ok_or("missing runtime isolate")?;
        let context = self.context.as_ref().ok_or("missing runtime context")?;
        Ok((isolate, context))
    }
}

#[test]
fn writes_fixture_feature_state_when_requested() -> Result<(), String> {
    let Some(input) = std::env::var_os("KRR_HTML_FEATURE_INPUT") else {
        return Ok(());
    };
    let input = PathBuf::from(input).canonicalize().map_err(test_error)?;
    let html = fs::read_to_string(&input).map_err(test_error)?;
    let origin = url::Url::from_file_path(&input).map_err(|()| "invalid origin")?;
    let source = HtmlBrowserSource::new(html.clone(), origin.as_str()).map_err(test_error)?;
    let expression = std::env::var("KRR_HTML_FEATURE_EXPRESSION").map_err(test_error)?;
    let nonce = std::env::var("KRR_HTML_FEATURE_NONCE").map_err(test_error)?;
    let binary_sha = std::env::var("KRR_HTML_FEATURE_BINARY_SHA256").map_err(test_error)?;
    let output =
        PathBuf::from(std::env::var_os("KRR_HTML_FEATURE_OUTPUT").ok_or("missing output")?);
    let mut session = StaticHtmlRuntime
        .start_interactive(&source)
        .map_err(test_error)?;
    let state = observe_state(&mut session, &expression)?;
    let hash = html_hash(&html);
    let report = json!({"htmlSha256": hash, "executionNonce": nonce, "binarySha256": binary_sha, "state": state});
    fs::write(
        output,
        serde_json::to_vec_pretty(&report).map_err(test_error)?,
    )
    .map_err(test_error)
}

fn html_hash(html: &str) -> String {
    Sha256::digest(html.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
#[path = "session_feature_diagnostic_child_tests.rs"]
mod child_process_tests;

fn test_error<E: std::fmt::Display>(error: E) -> String {
    error.to_string()
}

#[test]
fn state_observation_rejects_json_undefined_values() -> Result<(), String> {
    let source = HtmlBrowserSource::new(
        "<p id=state>ready</p>",
        "https://example.test/undefined-feature.html",
    )
    .map_err(test_error)?;
    let mut session = StaticHtmlRuntime
        .start_interactive(&source)
        .map_err(test_error)?;
    for expression in ["undefined", "Symbol('not-json')"] {
        let error = observe_state(&mut session, expression)
            .err()
            .ok_or("undefined observation must return Err")?;
        assert!(!error.is_empty(), "observation error must be reported");
    }
    Ok(())
}

use crate::private_v8 as v8;

#[path = "session_feature_diagnostic_state_script_tests.rs"]
mod state_script;
use state_script::observe_state;
use state_script::with_success;
