use super::{HtmlDocument, JsRuntime, StaticHtmlRuntime};
use crate::private_v8 as v8;
use crate::renderer::backends::HtmlBrowserSource;
use crate::renderer::backends::html_runtime::types::HtmlRuntimeError;
use crate::renderer::backends::html_runtime_lifecycle_tests::LATER_BODY_ONLOAD_CASES;

impl StaticHtmlRuntime {
    pub(crate) fn start(
        &self,
        source: &str,
    ) -> Result<super::StaticHtmlRuntimeSession, HtmlRuntimeError> {
        self.start_document(HtmlDocument::parse(source))
    }
}

#[test]
fn static_window_load_rejection_is_forwarded_to_the_renderer() {
    let result = StaticHtmlRuntime.start(
        "<script>window.addEventListener('load', () => { throw new Error('load'); });</script>",
    );

    assert!(matches!(
        result,
        Err(HtmlRuntimeError::JavaScriptException(message)) if message.contains("load")
    ));
}

#[test]
fn interactive_browser_body_onload_follows_parser_order() {
    let source = must_result(HtmlBrowserSource::new(
        r#"<head><script>window.onload = () => { document.getElementById('status').textContent = 'head'; };</script></head><body onload="document.getElementById('status').textContent = 'body'"><p id=status></p><script>window.onload = () => { document.getElementById('status').textContent = 'body-script'; };</script></body>"#,
        "https://example.test/index.html",
    ));

    let snapshot =
        must_result(must_result(StaticHtmlRuntime.start_interactive(&source)).snapshot());

    assert!(
        snapshot.contains(r#"<p id="status">body-script</p>"#),
        "{snapshot}"
    );
    assert!(
        !snapshot.contains(r#"<p id="status">body</p>"#),
        "{snapshot}"
    );
    assert!(
        !snapshot.contains(r#"<p id="status">head</p>"#),
        "{snapshot}"
    );
}

#[test]
fn interactive_duplicate_body_onload_survives_earlier_attribute_removal() {
    let source = must_result(HtmlBrowserSource::new(
        r#"<body onload="document.getElementById('status').textContent = 'first-body'"><p id=status>Waiting</p><script>document.body.removeAttribute('onload'); globalThis.__krrInstallStaticBodyLoadHandler = () => {};</script><body onload="document.getElementById('status').textContent = 'later-body'">"#,
        "https://example.test/index.html",
    ));

    let snapshot =
        must_result(must_result(StaticHtmlRuntime.start_interactive(&source)).snapshot());

    assert!(
        snapshot.contains(r#"<p id="status">later-body</p>"#),
        "{snapshot}"
    );
}

#[test]
fn interactive_later_duplicate_body_onload_preserves_live_parser_state() {
    let first = "document.getElementById('status').textContent = 'first'";
    for (middle, later, expected) in LATER_BODY_ONLOAD_CASES {
        let source = must_result(HtmlBrowserSource::new(
            format!(
                r#"<body onload="{first}"><p id=status>Waiting</p><script>{middle}</script>{later}"#
            ),
            "https://example.test/index.html",
        ));
        let snapshot =
            must_result(must_result(StaticHtmlRuntime.start_interactive(&source)).snapshot());
        assert!(
            snapshot.contains(&format!(">{expected}</p>")),
            "{}: {snapshot}",
            source.raw_html
        );
    }
}

#[test]
fn script_context_setup_rejects_invalid_document_urls_in_both_modes() {
    JsRuntime::initialize();
    let mut static_isolate = v8::Isolate::new(Default::default());
    let static_result =
        StaticHtmlRuntime::execute_inline_scripts(&mut static_isolate, &[], None, None, "http://[");
    assert!(matches!(
        static_result,
        Err(HtmlRuntimeError::DomBridge(message))
            if message.starts_with("invalid document URL:")
    ));

    let mut interactive_isolate = v8::Isolate::new(Default::default());
    let interactive_result = StaticHtmlRuntime::execute_interactive_scripts(
        &mut interactive_isolate,
        &[],
        None,
        None,
        "http://[",
    );
    assert!(matches!(
        interactive_result,
        Err(HtmlRuntimeError::DomBridge(message))
            if message.starts_with("invalid document URL:")
    ));
}

#[test]
fn public_xhr_rejections_report_completed_status() {
    let snapshot = must_result(
        must_result(StaticHtmlRuntime.start(
        r#"<p id=post></p><p id=get></p><script>
          function probe(method, id) {
            const request = new XMLHttpRequest();
            request.open(method, 'https://example.test/data.txt');
            request.send();
            document.getElementById(id).textContent = `${request.status}:${request.statusText}:${request.readyState}`;
          }
          probe('POST', 'post');
          probe('GET', 'get');
        </script>"#,
        ))
        .snapshot(),
    );
    assert!(
        snapshot.contains("0:dynamic request method is not allowed: POST:4"),
        "{snapshot}"
    );
    assert!(
        snapshot.contains("0:dynamic requests require an interactive session:4"),
        "{snapshot}"
    );
}

#[test]
fn inline_scripts_forward_body_onload_install_errors() {
    let result = StaticHtmlRuntime::run_inline_interactive_scripts(
        "https://example.test/index.html",
        &[super::HtmlDocumentScript::Source(
            "document.body.dataset.ready = 'yes';".to_string(),
        )],
        Some(0),
        None,
        &mut |script, _source| Err(HtmlRuntimeError::JavaScriptCompile(script.to_string())),
    );

    assert!(matches!(
        result,
        Err(HtmlRuntimeError::JavaScriptCompile(message)) if message == "krr-html-body-onload"
    ));
}

#[test]
fn accept_interactive_script_result_forwards_non_javascript_errors() {
    assert!(matches!(
        StaticHtmlRuntime::accept_interactive_script_result(
            Err(HtmlRuntimeError::JavaScriptCompile("compile failed".to_string())),
            "https://example.test/index.html",
            "inline-script",
        ),
        Err(HtmlRuntimeError::JavaScriptCompile(message))
            if message == "compile failed"
    ));
}

#[test]
fn accept_interactive_script_result_logs_javascript_exception_as_non_fatal() {
    assert_eq!(
        StaticHtmlRuntime::accept_interactive_script_result(
            Err(HtmlRuntimeError::JavaScriptException(
                "listener failed".to_string()
            )),
            "https://example.test/index.html",
            "inline-script",
        ),
        Ok(())
    );
}

#[path = "session_runtime_lifecycle_interactive_tests.rs"]
mod lifecycle_interactive;

#[path = "session_runtime_lifecycle_window_tests.rs"]
mod lifecycle_window;
use lifecycle_window::must_result;
