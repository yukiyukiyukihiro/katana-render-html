use super::*;

#[test]
fn relative_link_emits_resolved_navigation() -> TestResult {
    let mut session = start("<a href=guide/next.html>Next</a>")?;
    click_first_target(&mut session)?;
    assert_eq!(
        session
            .take_navigation()
            .map(|navigation| navigation.url.as_str().to_string()),
        Some("https://example.test/docs/guide/next.html".to_string())
    );
    Ok(())
}

#[test]
fn relative_link_navigation_preserves_the_target_fragment() -> TestResult {
    let mut session = start("<a href='linked-panel.html#linked-target'>Next</a>")?;
    click_first_target(&mut session)?;
    assert_eq!(
        session
            .take_navigation()
            .map(|navigation| navigation.url.as_str().to_string()),
        Some("https://example.test/docs/linked-panel.html#linked-target".to_string())
    );
    Ok(())
}

#[test]
fn rejected_runtime_url_update_preserves_a_usable_document_and_location() -> TestResult {
    let mut session = start(&fragment_document())?;
    let before = session
        .runtime
        .observe_feature_state("location.href")
        .map_err(to_string)?;
    assert!(session.runtime.update_document_url("not a URL").is_err());
    assert_eq!(
        session
            .runtime
            .observe_feature_state("location.href")
            .map_err(to_string)?,
        before
    );
    navigate_fragment(&mut session, "target")?;
    assert_eq!(
        session
            .runtime
            .observe_feature_state("location.hash")
            .map_err(to_string)?,
        "#target"
    );
    Ok(())
}

#[test]
fn fragment_navigation_rounds_existing_anchor_and_preserves_missing_anchor_scroll() -> TestResult {
    let source = HtmlBrowserSource::new(
        "<style>html,body{margin:0}</style><div style='height:229.25px'></div><section id=target style='height:1px'></section><div style='height:45.65625px'></div><section id=target2 style='height:1px'></section><div style='height:1000px'></div>",
        "https://example.test/docs/index.html",
    )
    .map_err(to_string)?;
    let viewport = HtmlBrowserViewport::new(320, 240, 1.0).map_err(to_string)?;
    let mut session = super::super::super::HtmlInteractiveSession::start(source.clone(), viewport)
        .map_err(to_string)?;
    let raw_position = session.layout().map_err(to_string)?.anchor_positions["target"];
    let second_position = session.layout().map_err(to_string)?.anchor_positions["target2"];
    assert!((raw_position - 229.25).abs() < 0.001);
    assert!((second_position - 275.90625).abs() < 0.001);

    navigate_fragment(&mut session, "target")?;
    assert_eq!(session.scroll_geometry.scroll_y, 229.0);

    session
        .resize(HtmlBrowserViewport::new(320, 240, 1.0).map_err(to_string)?)
        .map_err(to_string)?;
    assert_eq!(session.scroll_geometry.scroll_y, raw_position);

    navigate_fragment(&mut session, "target2")?;
    assert_eq!(session.scroll_geometry.scroll_y, 276.0);

    assert_missing_fragment_preserves_fractional_scroll(&mut session)?;

    assert_clamped_fragment(&source)?;
    Ok(())
}

fn assert_missing_fragment_preserves_fractional_scroll(
    session: &mut super::super::super::HtmlInteractiveSession,
) -> TestResult {
    session.scroll_geometry.scroll_y = 123.75;
    let before_missing = session.scroll_geometry.scroll_y;
    navigate_fragment(session, "missing")?;
    assert_eq!(session.scroll_geometry.scroll_y, before_missing);
    Ok(())
}

fn assert_clamped_fragment(source: &HtmlBrowserSource) -> TestResult {
    let viewport = HtmlBrowserViewport::new(320, 2_000, 1.0).map_err(to_string)?;
    let mut session = super::super::super::HtmlInteractiveSession::start(source.clone(), viewport)
        .map_err(to_string)?;
    navigate_fragment(&mut session, "target2")?;
    assert_eq!(session.scroll_geometry.scroll_y, 0.0);
    Ok(())
}

fn navigate_fragment(
    session: &mut super::super::super::HtmlInteractiveSession,
    fragment: &str,
) -> TestResult {
    let origin =
        HtmlBrowserOrigin::parse(format!("https://example.test/docs/index.html#{fragment}"))
            .map_err(to_string)?;
    session.apply_fragment_navigation(origin).map_err(to_string)
}
