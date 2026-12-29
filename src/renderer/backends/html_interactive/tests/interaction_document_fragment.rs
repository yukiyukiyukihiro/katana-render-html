use super::*;

#[test]
fn initial_document_fragment_scrolls_before_the_first_public_frame() -> TestResult {
    let source = HtmlBrowserSource::new(
        initial_fragment_document(),
        "https://example.test/docs/index.html#%74arget",
    )
    .map_err(to_string)?;
    let viewport = HtmlBrowserViewport::new(320, 240, 1.0).map_err(to_string)?;

    let mut session =
        super::super::super::HtmlInteractiveSession::start(source, viewport).map_err(to_string)?;

    assert!(session.scroll_geometry.scroll_y > 0.0);
    assert!(session.take_navigation().is_none());
    assert!(
        session
            .latest_frame()
            .is_some_and(|frame| frame_contains_rgb(frame, [232, 199, 255]))
    );
    assert_eq!(
        session.latest_frame().map(|frame| frame.origin.as_str()),
        Some("https://example.test/docs/index.html#%74arget")
    );
    Ok(())
}

#[test]
fn initial_document_fragment_reflows_to_the_target_after_viewport_resize() -> TestResult {
    let source = HtmlBrowserSource::new(
        linked_fragment_document(),
        "https://example.test/docs/linked-panel.html#linked-target",
    )
    .map_err(to_string)?;
    let initial_viewport = HtmlBrowserViewport::new(1, 1, 1.0).map_err(to_string)?;
    let mut session = super::super::super::HtmlInteractiveSession::start(source, initial_viewport)
        .map_err(to_string)?;

    session
        .resize(HtmlBrowserViewport::new(320, 1, 2.0).map_err(to_string)?)
        .map_err(to_string)?;
    session
        .resize(HtmlBrowserViewport::new(1946, 1292, 2.0).map_err(to_string)?)
        .map_err(to_string)?;

    let frame = session.latest_frame().ok_or("missing resized frame")?;
    assert!(frame_matching_rgb_pixels(frame, [232, 199, 255]) >= 1_000);
    Ok(())
}

#[test]
fn explicit_scroll_releases_fragment_resize_alignment() -> TestResult {
    let source = HtmlBrowserSource::new(
        initial_fragment_document(),
        "https://example.test/docs/index.html#target",
    )
    .map_err(to_string)?;
    let viewport = HtmlBrowserViewport::new(320, 240, 1.0).map_err(to_string)?;
    let mut session =
        super::super::super::HtmlInteractiveSession::start(source, viewport).map_err(to_string)?;

    assert_eq!(session.resize_anchor.as_deref(), Some("target"));
    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: 0.0,
            delta_y: -1.0,
        })
        .map_err(to_string)?;

    assert!(session.resize_anchor.is_none());
    Ok(())
}

fn linked_fragment_document() -> String {
    "<!doctype html><html lang=en><head><meta charset=utf-8><style>\
     main { margin: 24px; padding: 24px; border: 2px solid #8e78a9; background: #f4d7ff; }\
     h1 { margin: 0 0 12px; font-size: 30px; color: #17372a; }\
     p { margin: 0 0 12px; } a { color: #0969da; }\
     #linked-target { padding: 16px; border: 2px solid #7d5ba6; background: #e8c7ff; }\
     </style></head><body><main><h1>Linked panel loaded by KRR</h1>\
     <p>KatanA forwarded file navigation to the active KRR HTML session.</p>\
     <div style='height: 900px'></div><section id=linked-target>\
     <h1>Linked fragment target loaded by KRR</h1>\
     <p>The initial KRR frame applied the complete document URL fragment.</p>\
     <a href=index.html>Back to preview</a></section>\
     <div style='height: 400px'></div></main></body></html>"
        .to_string()
}

fn initial_fragment_document() -> String {
    "<style>#target { background: #e8c7ff; height: 120px; }</style>\
     <div style='height: 900px'></div><section id=target>Target</section>\
     <div style='height: 400px'></div>"
        .to_string()
}

#[test]
fn resize_and_scroll_keep_the_frame_at_the_requested_viewport() -> TestResult {
    let mut session = start(long_document())?;
    let viewport = HtmlBrowserViewport::new(480, 160, 1.0).map_err(to_string)?;
    session.resize(viewport).map_err(to_string)?;
    session
        .dispatch_input(HtmlBrowserInput::Scroll {
            delta_x: 0.0,
            delta_y: 80.0,
        })
        .map_err(to_string)?;
    let frame = session
        .latest_frame()
        .ok_or_else(|| "resized frame must exist".to_string())?;
    assert_eq!(frame.viewport, viewport);
    assert_eq!(frame.pixels.len(), 480 * 160 * 4);
    Ok(())
}

fn long_document() -> &'static str {
    "<p>one</p><p>two</p><p>three</p><p>four</p><p>five</p><p>six</p><p>seven</p><p>eight</p><p>nine</p><p>ten</p><p>eleven</p>"
}
