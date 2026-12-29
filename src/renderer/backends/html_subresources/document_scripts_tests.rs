use super::load_scripts;
use crate::renderer::backends::html_browser::HtmlBrowserSource;
use crate::renderer::backends::html_document::{HtmlDocument, HtmlDocumentScript};
use crate::renderer::backends::html_subresources::HtmlSubresourceLoader;

fn script_sources(scripts: &[HtmlDocumentScript]) -> Vec<&str> {
    scripts.iter().map(HtmlDocumentScript::source).collect()
}

#[test]
fn inline_iframe_ignores_non_script_data_and_preserves_executable_script_order() {
    let (scripts, _) = inline_frame_scripts(
        r#"<iframe id=frame data-krr-local-frame></iframe>"#,
        r#"<script type="application/json">{"value":1}</script><script>first()</script><script>second()</script>"#,
    );
    assert_eq!(script_sources(&scripts), ["first()", "second()"]);
}

fn must_result<T, E>(result: Result<T, E>) -> T {
    assert!(result.is_ok());
    let mut values = result.into_iter().collect::<Vec<_>>();
    values.remove(0)
}

fn inline_frame_scripts(html: &str, child_html: &str) -> (Vec<HtmlDocumentScript>, Option<usize>) {
    let source = must_result(HtmlBrowserSource::new(
        html,
        "https://example.test/index.html",
    ));
    let loader = HtmlSubresourceLoader::new(&source);
    let mut document = HtmlDocument::parse(&source.raw_html);
    let frame = must_result(
        document
            .get_element_by_id("frame")
            .ok_or("frame must exist"),
    );
    let frame = must_result(document.node(frame));
    let mut child = HtmlDocument::parse(child_html);
    let child_root = must_result(
        child
            .query_selector("html")
            .ok_or("child document must have an html root"),
    );
    let child_root = must_result(child.node(child_root));
    frame.children.borrow_mut().push(child_root);

    load_scripts(&loader, &document)
}

#[test]
fn body_onload_after_an_inline_iframe_keeps_the_iframe_script_before_it() {
    let (scripts, body_onload_script_index) = inline_frame_scripts(
        r#"<iframe id=frame data-krr-local-frame></iframe><body></body><body onload="window.onload = parent">"#,
        r#"<script id=child>window.onload = child;</script>"#,
    );

    assert_eq!(script_sources(&scripts), ["window.onload = child;"]);
    assert_eq!(body_onload_script_index, Some(1));
}

#[test]
fn body_onload_before_an_inline_iframe_runs_before_the_iframe_script() {
    let (scripts, body_onload_script_index) = inline_frame_scripts(
        r#"<body onload="window.onload = body"><iframe id=frame data-krr-local-frame></iframe>"#,
        r#"<script id=child>window.onload = child;</script>"#,
    );

    assert_eq!(script_sources(&scripts), ["window.onload = child;"]);
    assert_eq!(body_onload_script_index, Some(0));
}

#[test]
fn body_onload_after_a_network_iframe_keeps_following_script_order() {
    let source = must_result(HtmlBrowserSource::new(
        r#"<script>before</script><iframe src="frame.html"></iframe><script>after</script><body onload="body">"#,
        "https://example.test/index.html",
    ));
    let loader = HtmlSubresourceLoader::new(&source);
    let document = HtmlDocument::parse(&source.raw_html);

    let (scripts, body_onload_script_index) = load_scripts(&loader, &document);

    assert_eq!(script_sources(&scripts), ["before", "after"]);
    assert_eq!(body_onload_script_index, Some(2));
}

#[test]
fn foster_parented_iframe_keeps_parser_position_for_body_onload() {
    let (scripts, body_onload_script_index) = inline_frame_scripts(
        r#"<table><script>before</script><body onload="body"><iframe id=frame data-krr-local-frame></iframe></table>"#,
        r#"<script id=child>frame</script>"#,
    );

    assert_eq!(script_sources(&scripts), ["before", "frame"]);
    assert_eq!(body_onload_script_index, Some(1));
}

#[test]
fn foster_parented_iframes_keep_each_parser_position_across_parent_scripts() {
    let source = must_result(HtmlBrowserSource::new(
        r#"<iframe id=a data-krr-local-frame></iframe><table><script>parent</script><body onload="body"><iframe id=b data-krr-local-frame></iframe></table>"#,
        "https://example.test/index.html",
    ));
    let loader = HtmlSubresourceLoader::new(&source);
    let mut document = HtmlDocument::parse(&source.raw_html);
    for (id, script) in [("a", "a"), ("b", "b")] {
        let frame = must_result(document.get_element_by_id(id).ok_or("frame must exist"));
        let frame = must_result(document.node(frame));
        let mut child = HtmlDocument::parse(&format!("<script id=child>{script}</script>"));
        let child_script = must_result(
            child
                .get_element_by_id("child")
                .ok_or("child script must exist"),
        );
        let child_script = must_result(child.node(child_script));
        frame.children.borrow_mut().push(child_script);
    }

    let (scripts, body_onload_script_index) = load_scripts(&loader, &document);

    assert_eq!(script_sources(&scripts), ["a", "parent", "b"]);
    assert_eq!(body_onload_script_index, Some(2));
}

#[test]
fn scripts_inside_foreign_svg_iframes_are_not_collected() {
    let source = must_result(HtmlBrowserSource::new(
        r#"<iframe id=frame data-krr-local-frame></iframe>"#,
        "https://example.test/index.html",
    ));
    let loader = HtmlSubresourceLoader::new(&source);
    let mut document = HtmlDocument::parse(&source.raw_html);
    let frame = must_result(
        document
            .get_element_by_id("frame")
            .ok_or("frame must exist"),
    );
    let frame = must_result(document.node(frame));
    let child = HtmlDocument::parse(
        r#"<svg><iframe><script>foreign</script></iframe></svg><script>html</script>"#,
    );
    let child_nodes = child.document.children.borrow().clone();
    frame.children.borrow_mut().extend(child_nodes);

    let (scripts, _) = load_scripts(&loader, &document);

    assert_eq!(script_sources(&scripts), ["html"]);
}
