use super::*;

#[test]
fn cross_origin_link_is_rejected_without_a_navigation_event() -> TestResult {
    let mut session = start("<a id=remote href=https://other.example/next.html>Remote</a>")?;
    let error = required_error(click_element(&mut session, "remote"), "cross-origin link")?;

    assert!(error.contains("navigation is not allowed"));
    assert!(session.take_navigation().is_none());
    Ok(())
}

#[test]
fn summary_click_propagates_click_and_toggle_listener_errors() -> TestResult {
    assert_summary_click_error("click", "summary click error")?;
    assert_summary_click_error("toggle", "summary toggle error")
}

#[test]
fn input_dispatch_surfaces_runtime_errors_without_host_fallbacks() -> TestResult {
    assert_invalid_link_target_is_reported()?;
    assert_unsupported_link_scheme_is_reported()?;
    assert_removed_details_target_is_reported()?;
    assert_timeout_discards_runtime_for_later_input()?;
    Ok(())
}

fn assert_invalid_link_target_is_reported() -> TestResult {
    let mut session = start("<a id=broken href='http://[invalid'>Broken</a>")?;
    let error = required_error(click_element(&mut session, "broken"), "invalid href")?;
    assert!(error.contains("link target is invalid"));
    Ok(())
}

fn assert_unsupported_link_scheme_is_reported() -> TestResult {
    let mut session = start("<a id=mail href=mailto:test@example.test>Mail</a>")?;
    let error = required_error(
        click_element(&mut session, "mail"),
        "unsupported link scheme",
    )?;
    assert!(error.contains("unsupported"));
    Ok(())
}

fn assert_removed_details_target_is_reported() -> TestResult {
    let mut session = start("<details><summary id=toggle>More</summary></details>")?;
    let target = session
        .hit_targets
        .iter_mut()
        .find(|target| matches!(target.kind, HitTargetKind::Summary { .. }))
        .ok_or_else(|| "summary target must exist".to_string())?;
    target.kind = HitTargetKind::Summary {
        details_node_id: u64::MAX,
    };
    let error = required_error(
        click_element(&mut session, "toggle"),
        "stale details target",
    )?;
    assert!(error.contains("does not exist"));
    Ok(())
}

fn assert_timeout_discards_runtime_for_later_input() -> TestResult {
    let mut session = start(
        "<input id=entry value=initial><button id=run onclick=\"for (;;) {}\">Run</button><div style='height: 1000px'></div>",
    )?;
    click_element(&mut session, "entry")?;
    let timeout = required_error(click_element(&mut session, "run"), "handler timeout")?;
    assert!(timeout.contains("timed out"));
    session
        .dispatch_input(HtmlBrowserInput::Text {
            text: "after timeout".to_string(),
        })
        .map_err(to_string)?;
    let scroll_error = required_error(
        session
            .dispatch_input(HtmlBrowserInput::Scroll {
                delta_x: NO_HORIZONTAL_SCROLL,
                delta_y: UNIT_SCROLL_DELTA,
            })
            .map_err(to_string),
        "discarded runtime scroll",
    )?;
    assert!(scroll_error.to_string().contains("discarded"));
    Ok(())
}

fn required_error(result: TestResult, subject: &str) -> TestResult<String> {
    match result {
        Ok(()) => Err(format!("{subject} must fail")),
        Err(error) => Ok(error),
    }
}

fn assert_summary_click_error(listener: &str, message: &str) -> TestResult {
    let selector = if listener == "click" {
        "summary"
    } else {
        "details"
    };
    let document = format!(
        "<details><summary id=summary>More</summary></details><script>document.querySelector('{selector}').addEventListener('{listener}', () => {{ throw new Error('{message}'); }});</script>"
    );
    let mut session = start(&document)?;
    let error = required_error(click_element(&mut session, "summary"), message)?;

    assert!(error.contains(message));
    Ok(())
}
