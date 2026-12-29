use super::*;

#[test]
fn fragment_navigation_updates_saved_location_without_replacing_it() -> TestResult {
    let html = format!(
        "{}<script>globalThis.savedLocation = location;</script>",
        fragment_document()
    );
    let mut session = start(&html)?;
    for fragment in ["#target", "#%74arget", "#missing", ""] {
        let href = format!("https://example.test/docs/index.html{fragment}");
        let origin = HtmlBrowserOrigin::parse(&href).map_err(to_string)?;
        session
            .apply_fragment_navigation(origin)
            .map_err(to_string)?;
        let state = session.runtime.observe_feature_state(
            "({same:location===savedLocation,documentSame:document.location===savedLocation,hash:savedLocation.hash,href:savedLocation.href})",
        ).map_err(to_string)?;
        assert_eq!(
            state,
            serde_json::json!({
                "same":true,"documentSame":true,"hash":fragment,"href":href
            })
        );
    }
    Ok(())
}

#[test]
fn same_document_fragment_scrolls_without_host_navigation_or_runtime_reset() -> TestResult {
    let mut session = start(&fragment_document())?;
    click_element(&mut session, "mutate")?;
    click_element(&mut session, "jump")?;

    assert!(session.take_navigation().is_none());
    assert_eq!(
        session.source.origin.as_str(),
        "https://example.test/docs/index.html#%74arget"
    );
    assert!(session.scroll_geometry.scroll_y > 0.0);
    assert!(
        session
            .runtime
            .snapshot()
            .map_err(to_string)?
            .contains("changed")
    );
    assert_eq!(
        session.latest_frame().map(|frame| frame.origin.as_str()),
        Some("https://example.test/docs/index.html#%74arget")
    );
    Ok(())
}

#[test]
fn same_document_fragment_removal_scrolls_to_top_without_host_navigation() -> TestResult {
    let mut session = start(&fragment_document())?;
    click_element(&mut session, "jump")?;
    assert!(session.scroll_geometry.scroll_y > 0.0);

    click_element(&mut session, "top")?;

    assert!(session.take_navigation().is_none());
    assert_eq!(
        session.source.origin.as_str(),
        "https://example.test/docs/index.html"
    );
    assert_eq!(session.scroll_geometry.scroll_y, 0.0);
    Ok(())
}

#[test]
fn same_url_without_a_fragment_remains_a_main_document_navigation() -> TestResult {
    let mut session = start("<a id=reload href=index.html>Reload</a>")?;
    click_element(&mut session, "reload")?;
    assert_eq!(
        session
            .take_navigation()
            .map(|navigation| navigation.url.as_str().to_string()),
        Some("https://example.test/docs/index.html".to_string())
    );
    Ok(())
}

#[test]
fn missing_fragment_keeps_scroll_and_legacy_named_anchor_is_supported() -> TestResult {
    let mut session = start(&fragment_document())?;
    click_element(&mut session, "jump")?;
    let target_scroll = session.scroll_geometry.scroll_y;

    click_element(&mut session, "missing-link")?;
    assert_eq!(session.scroll_geometry.scroll_y, target_scroll);
    assert!(session.take_navigation().is_none());

    click_element(&mut session, "legacy-jump")?;
    assert!(session.scroll_geometry.scroll_y > 0.0);
    assert_eq!(
        session.source.origin.as_str(),
        "https://example.test/docs/index.html#legacy"
    );
    Ok(())
}

pub(super) fn fragment_document() -> String {
    format!(
        "<button id=mutate onclick=\"document.getElementById('state').textContent='changed'\">Mutate</button>\
         <p id=state>initial</p><a id=jump href=#%74arget>Jump</a>\
         <a id=top href=index.html>Top</a><a id=missing-link href=#absent>Missing</a>\
         <a id=legacy-jump href=#legacy>Legacy</a>{}\
         <h2 id=target>Target</h2><a name=legacy>Legacy target</a><p>After target</p>",
        "<p>spacer</p>".repeat(30)
    )
}

#[test]
fn a_static_link_uses_the_published_anchor_and_updates_the_frame() -> TestResult {
    let html = "<style>html,body{margin:0}a{display:block;height:40px}</style><a id=jump href=#dest>Jump</a><div id=dest style='height:1200px'>Destination</div>";
    let mut session = start(html)?;
    assert_eq!(
        session
            .published_anchor_position("dest")
            .map_err(to_string)?,
        Some(40.0)
    );
    click_element(&mut session, "jump")?;
    assert_eq!(session.scroll_geometry.scroll_y, 40.0);
    assert_eq!(session.latest_frame().map(|f| f.scroll_y), Some(40.0));
    Ok(())
}

#[test]
fn a_link_that_grows_on_focus_requires_a_new_anchor_position() -> TestResult {
    let html = "<style>html,body{margin:0}a{display:block;height:40px}a:focus{height:130px}</style><a id=jump href=#dest>Jump</a><div id=dest style='height:1200px'>Destination</div>";
    let mut session = start(html)?;
    assert_eq!(
        session
            .published_anchor_position("dest")
            .map_err(to_string)?,
        Some(40.0)
    );
    click_element(&mut session, "jump")?;
    assert_eq!(session.scroll_geometry.scroll_y, 130.0);
    Ok(())
}

#[test]
fn scripted_links_do_not_reuse_anchor_positions() -> TestResult {
    let session = start(&fragment_document())?;
    assert_eq!(
        session
            .published_anchor_position("target")
            .map_err(to_string)?,
        None
    );
    Ok(())
}

#[test]
fn an_input_prevents_anchor_reuse_before_and_after_focus() -> TestResult {
    let mut session = start("<input id=field><div id=dest>Destination</div>")?;
    assert!(!session.input_values.is_empty());
    assert!(session.published_anchors.contains_key("dest"));
    assert_eq!(
        session
            .published_anchor_position("dest")
            .map_err(to_string)?,
        None
    );
    click_element(&mut session, "field")?;
    assert!(session.focused_input.is_some());
    assert!(session.published_anchors.contains_key("dest"));
    assert_eq!(
        session
            .published_anchor_position("dest")
            .map_err(to_string)?,
        None
    );
    Ok(())
}
