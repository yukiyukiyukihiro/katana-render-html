use super::*;

#[test]
fn anchor_hash_resolves_href_against_the_current_document_location() -> TestResult {
    let mut session = start(ANCHOR_HASH_DOCUMENT)?;
    let initial = session
        .runtime
        .observe_feature_state(ANCHOR_HASH_SCRIPT)
        .map_err(to_string)?;
    assert_eq!(initial, anchor_hash_expected());

    let origin = HtmlBrowserOrigin::parse("https://example.test/docs/index.html#current")
        .map_err(to_string)?;
    session
        .apply_fragment_navigation(origin)
        .map_err(to_string)?;
    let after_location_change = session
        .runtime
        .observe_feature_state("document.querySelector('#empty').hash")
        .map_err(to_string)?;
    assert_eq!(after_location_change, "");
    Ok(())
}

#[test]
fn navigation_all_toc_links_composes_anchor_hash_and_target_lookup() -> TestResult {
    let mut session = start(NAVIGATION_DOCUMENT)?;
    let state = session
        .runtime
        .observe_feature_state(
            "({links:[...document.querySelectorAll('.toc-item[href^=\"#\"]')].map(a=>({hash:a.hash,text:a.textContent,target:document.querySelector(a.hash)?.textContent||\"\"}))})",
        )
        .map_err(to_string)?;
    assert_eq!(
        state,
        serde_json::json!({
            "links": [
                {"hash":"#a","text":"第一節","target":"第一節上位項目の架空本文。"},
                {"hash":"#b","text":"第二節","target":"第二節中間位置の架空本文。"},
                {"hash":"#c","text":"第三節","target":"第三節最下部の架空本文。"}
            ]
        })
    );
    Ok(())
}

#[test]
fn nonexistent_file_origin_navigates_all_toc_fragments_without_host_navigation() -> TestResult {
    let fixture = tempfile::tempdir().map_err(to_string)?;
    let missing_parent = fixture.path().join("missing");
    let missing = missing_parent.join("index.html");
    assert!(!missing_parent.exists());
    assert!(!missing.exists());
    let origin = url::Url::from_file_path(&missing)
        .map_err(|()| "missing file origin must be a valid URL".to_string())
        .map(|url| url.to_string())?;
    let source = HtmlBrowserSource::new(NAVIGATION_DOCUMENT, origin.as_str()).map_err(to_string)?;
    let viewport = HtmlBrowserViewport::new(TOC_VIEWPORT_WIDTH, TOC_VIEWPORT_HEIGHT, 1.0)
        .map_err(to_string)?;
    let mut session =
        super::super::super::HtmlInteractiveSession::start(source, viewport).map_err(to_string)?;
    for (y, fragment) in [
        (TOC_FIRST_Y, "#a"),
        (TOC_SECOND_Y, "#b"),
        (TOC_THIRD_Y, "#c"),
    ] {
        assert_toc_fragment(&mut session, &origin, y, fragment)?;
    }
    Ok(())
}

fn assert_toc_fragment(
    session: &mut super::super::super::HtmlInteractiveSession,
    origin: &str,
    y: f32,
    fragment: &str,
) -> TestResult {
    let expected_scroll = toc_expected_scroll(session, fragment)?;
    dispatch_toc_click(session, y)?;
    let hash = session
        .runtime
        .observe_feature_state("location.hash")
        .map_err(to_string)?;
    assert_eq!(hash, serde_json::json!(fragment));
    assert_eq!(
        session.source.origin.as_str(),
        format!("{origin}{fragment}")
    );
    assert!(session.take_navigation().is_none());
    assert_eq!(session.scroll_geometry.scroll_y, expected_scroll);
    if fragment != "#a" {
        assert!(expected_scroll > 0.0, "{fragment} must scroll");
    }
    Ok(())
}

fn toc_expected_scroll(
    session: &mut super::super::super::HtmlInteractiveSession,
    fragment: &str,
) -> TestResult<f32> {
    let position = session
        .layout()
        .map_err(to_string)?
        .anchor_positions
        .get(&fragment[1..])
        .copied()
        .ok_or_else(|| format!("missing anchor {fragment}"))?;
    Ok(position.round().clamp(0.0, session.max_scroll()))
}

fn dispatch_toc_click(
    session: &mut super::super::super::HtmlInteractiveSession,
    y: f32,
) -> TestResult {
    const TOC_X: f32 = 106.0;
    for input in [
        HtmlBrowserInput::PointerMove { x: TOC_X, y },
        HtmlBrowserInput::PointerDown {
            x: TOC_X,
            y,
            button: 0,
        },
        HtmlBrowserInput::PointerUp {
            x: TOC_X,
            y,
            button: 0,
        },
    ] {
        session.dispatch_input(input).map_err(to_string)?;
    }
    Ok(())
}

fn anchor_hash_expected() -> serde_json::Value {
    serde_json::json!({
        "relative":"#part%20one",
        "absolute":"#target",
        "empty":"",
        "missing":"",
        "area":"#map",
        "plainType":"undefined"
    })
}
