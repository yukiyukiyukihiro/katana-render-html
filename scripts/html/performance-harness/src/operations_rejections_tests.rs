use super::*;

#[test]
fn full_y_helpers_reject_missing_progress_and_incomplete_top_restore(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut session = open_tall_session()?;
    let mut scroll_y = 0.0;
    let mut steps = 0;
    let stalled = scroll_to_bottom(&mut session, &mut scroll_y, 10_000.0, &mut steps);
    assert_eq!(
        stalled
            .err()
            .ok_or("scroll unexpectedly reached requested extent")?
            .to_string(),
        "full-Y scroll made no progress before bottom"
    );
    assert!(steps > 0 && scroll_y > 0.0);
    session.close()?;
    let mut session = open_tall_session()?;
    dispatch_scroll(&mut session, 1_000.0)?;
    let actual_scroll = session
        .latest_frame()
        .ok_or("missing scrolled frame")?
        .scroll_y;
    assert!(actual_scroll > 1.0);
    assert_eq!(
        prepare_top_scroll(&mut session, actual_scroll / 2.0)
            .err()
            .ok_or("undersized restore delta reached top")?
            .to_string(),
        "full-Y preparation did not return to scroll origin"
    );
    session.close()?;
    Ok(())
}

#[test]
fn full_y_scroll_helpers_propagate_errors_from_a_closed_real_session(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut session = open_tall_session()?;
    session.close()?;

    let mut scroll_y = 0.0;
    let mut steps = 0;
    assert!(scroll_to_bottom(&mut session, &mut scroll_y, 1.0, &mut steps).is_err());
    assert!(prepare_top_scroll(&mut session, 1.0).is_err());
    Ok(())
}

#[test]
fn pointer_operation_rejects_a_real_noop_outside_the_viewport(
) -> Result<(), Box<dyn std::error::Error>> {
    let viewport =
        HtmlBrowserViewport::new(TALL_PAGE_VIEWPORT_WIDTH, TALL_PAGE_VIEWPORT_HEIGHT, 1.0)?;
    let source = HtmlBrowserSource::new(
        "<style>body{margin:0}</style><div style='height:400px'></div>".to_owned(),
        "https://example.test/noop-pointer.html",
    )?;
    let mut session = HtmlRuntime.open(source, viewport)?;
    let plan = LegacyOperationPlan {
        fixture_sha256: String::new(),
        operation: "outside-viewport-noop".to_owned(),
        x: NOOP_POINTER_X,
        y: NOOP_POINTER_Y,
        expected_dom_state_path: std::path::PathBuf::new(),
        expected_dom_state_sha256: String::new(),
    };

    assert_eq!(
        super::super::perform_operation(&mut session, &plan)
            .err()
            .ok_or("no-op pointer operation unexpectedly succeeded")?
            .to_string(),
        "post-operation did not advance frame generation"
    );
    session.close()?;
    Ok(())
}

#[test]
fn full_y_rejects_a_short_document_measurement_from_a_scrolled_real_session(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut session = open_tall_session()?;
    dispatch_scroll(&mut session, SCROLL_TO_NONZERO_Y)?;
    let oversized_viewport = HtmlBrowserViewport::new(
        TALL_PAGE_VIEWPORT_WIDTH,
        SHORT_DOCUMENT_MISMATCH_VIEWPORT_HEIGHT,
        1.0,
    )?;

    assert_eq!(
        measure_full_y(&mut session, oversized_viewport)
            .err()
            .ok_or("short-document mismatch unexpectedly succeeded")?
            .to_string(),
        "short-document full-Y capture must begin at the top"
    );
    session.close()?;
    Ok(())
}

#[test]
fn full_y_rejects_a_bottom_clamp_mismatch_with_a_real_session(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut session = open_tall_session()?;
    let undersized_viewport = HtmlBrowserViewport::new(
        TALL_PAGE_VIEWPORT_WIDTH,
        BOTTOM_CLAMP_MISMATCH_VIEWPORT_HEIGHT,
        1.0,
    )?;

    assert_eq!(
        measure_full_y(&mut session, undersized_viewport)
            .err()
            .ok_or("bottom-clamp mismatch unexpectedly succeeded")?
            .to_string(),
        "full-Y did not reach the actual bottom clamp"
    );
    session.close()?;
    Ok(())
}
