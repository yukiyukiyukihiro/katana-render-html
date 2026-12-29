use super::*;

#[test]
fn duplicate_body_token_retains_its_parser_observed_onload_source() {
    let document = HtmlDocument::parse(
        r#"<body><script>document.body.removeAttribute('onload')</script><body onload="run()">"#,
    );

    assert_eq!(document.body_onload_script_index(), Some(1));
    assert_eq!(document.body_onload_source(), Some("run()"));
}

#[test]
fn body_onload_uses_later_duplicate_body_token_position() {
    let document =
        HtmlDocument::parse(r#"<body><script>window.onload=first</script><body onload="second">"#);

    assert_eq!(document.body_onload_script_index(), Some(1));
}

#[test]
fn later_body_onload_tokens_follow_html_parser_context_transitions() {
    for suffix in [
        "<template><body onload='ignored'></template><body onload='later'>",
        "<select><body onload='ignored'></select><body onload='later'>",
        "<table><select><tr><td><body onload='later'>",
        "<svg><body onload='later'>",
        "<svg><template><body onload='later'>",
        "<svg><foreignObject><template><body onload='ignored'></template><body onload='later'>",
        "</body></html><body onload='later'>",
    ] {
        let document = HtmlDocument::parse(&format!(
            "<body onload='first'><script>before()</script>{suffix}"
        ));
        let tokens = &document.later_body_onload_tokens;
        assert_eq!(tokens.len(), 1, "{suffix}");
        assert_eq!(tokens[0].source, "later", "{suffix}");
        assert_eq!(tokens[0].script_index, 1, "{suffix}");
        assert_eq!(tokens[0].source_order_index, 1, "{suffix}");
    }
    let document = HtmlDocument::parse(
        "<frameset onload='first'><frameset onload='ignored'><body onload='ignored'>",
    );
    assert!(document.later_body_onload_tokens.is_empty());
}

#[test]
fn frameset_onload_uses_its_source_position_for_the_window_load_handler() {
    let document = HtmlDocument::parse(
        r#"<head><script>headScript()</script></head><frameset onload="handler"><script>framesetScript()</script></frameset>"#,
    );

    assert_eq!(document.body_onload_script_index(), Some(1));
}

#[test]
fn foreign_svg_frameset_onload_does_not_set_the_window_load_handler_position() {
    let document = HtmlDocument::parse(
        r#"<script>firstScript()</script><svg><frameset onload="foreignHandler"></frameset></svg><script>secondScript()</script><body onload="handler">"#,
    );

    assert_eq!(document.body_onload_script_index(), Some(2));
}

#[test]
fn script_markup_inside_title_rcdata_does_not_shift_body_onload_position() {
    let document = HtmlDocument::parse(
        r#"<title><script>not a script</script></title><body onload="handler"><script>realScript()</script>"#,
    );

    assert_eq!(document.body_onload_script_index(), Some(0));
}

#[test]
fn script_inside_template_does_not_shift_body_onload_position() {
    let document = HtmlDocument::parse(
        r#"<head><script>headScript()</script></head><template><script>templateScript()</script></template><body onload="handler"><script>bodyScript()</script>"#,
    );

    assert_eq!(document.body_onload_script_index(), Some(1));
}

#[test]
fn iframe_inside_template_does_not_shift_body_onload_position() {
    let document = HtmlDocument::parse(
        r#"<template><iframe></iframe></template><body onload="handler"><iframe></iframe>"#,
    );

    assert_eq!(document.body_onload_source_order_index, Some(0));
}

#[test]
fn visible_iframe_before_body_onload_shifts_its_source_position() {
    let document = HtmlDocument::parse(r#"<iframe></iframe><body onload="handler">"#);

    assert_eq!(document.body_onload_source_order_index, Some(1));
}

#[test]
fn self_closing_foreign_template_does_not_hide_body_onload() {
    let document = HtmlDocument::parse(
        r#"<svg><template/></svg><body onload="handler"><script>bodyScript()</script>"#,
    );

    assert_eq!(document.body_onload_script_index(), Some(0));
}

#[test]
fn foreign_template_without_self_closing_does_not_hide_body_onload() {
    let document = HtmlDocument::parse(
        r#"<svg><template></svg><body onload="handler"><script>bodyScript()</script>"#,
    );

    assert_eq!(document.body_onload_script_index(), Some(0));
}

#[test]
fn implicit_foreign_template_pop_does_not_hide_body_onload() {
    let document = HtmlDocument::parse(
        r#"<template><svg><template></svg></template><body onload="handler()"><script>bodyScript()</script>"#,
    );

    assert_eq!(document.body_onload_script_index(), Some(0));
}

#[test]
fn many_visible_scripts_keep_body_onload_index_without_rescanning_the_document() {
    const SCRIPT_COUNT: usize = 50_000;
    let mut source = String::from("<body>");
    source.push_str(&"<script></script>".repeat(SCRIPT_COUNT));
    source.push_str(r#"<body onload="handler()">"#);
    assert!(source.len() < 16 * 1024 * 1024);

    let document = HtmlDocument::parse(&source);

    assert_eq!(document.body_onload_script_index(), Some(SCRIPT_COUNT));
}
