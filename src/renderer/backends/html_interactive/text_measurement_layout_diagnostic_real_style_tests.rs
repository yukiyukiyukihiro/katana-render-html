use super::*;

fn real_style() -> CssStyle {
    CssStyle::from_element(
        "p",
        &[(
            "style".to_string(),
            "color: #123456; font-size: 18px".to_string(),
        )],
        &CssStyle::browser_default(),
    )
}

fn real_flex_layout() -> Result<(), String> {
    let nodes = real_flex_nodes();
    let rendered = HtmlLayoutRenderer::render_with_clickable_nodes(
        &nodes,
        HtmlBrowserViewport {
            width: TEST_VIEWPORT_WIDTH,
            height: TEST_VIEWPORT_HEIGHT,
            device_scale_factor: 1.0,
        },
        0.0,
        &std::collections::HashMap::new(),
        None,
        &std::collections::HashSet::new(),
    )?;
    let root_box = rendered
        .element_boxes
        .iter()
        .find(|element_box| element_box.node_id == 1)
        .ok_or_else(|| "real flex root box should be present".to_string())?;
    assert_eq!((root_box.width, root_box.height), (120.0, 40.0));
    Ok(())
}

#[test]
fn disabled_layout_timing_scope_stays_empty_for_real_calls() -> Result<(), String> {
    let mut scope = TextMeasurementDiagnosticScope::enter(false);
    assert!(start_style_timing().is_none());
    assert!(start_taffy_timing().is_none());
    let styled = real_style();
    assert_eq!(styled.color, "#123456");
    real_flex_layout()?;
    assert_eq!(scope.finish(), TextMeasurementDiagnosticStats::default());
    Ok(())
}

#[test]
fn real_style_call_preserves_values_and_records_one_call() {
    let mut scope = TextMeasurementDiagnosticScope::enter(true);
    let styled = real_style();
    assert_eq!(styled.color, "#123456");
    assert_eq!(styled.font_size, 18.0);
    let stats = scope.finish();
    assert_eq!(stats.style_calls, 1);
}

#[test]
fn real_taffy_call_preserves_dimensions_and_records_calls() -> Result<(), String> {
    let mut scope = TextMeasurementDiagnosticScope::enter(true);
    real_flex_layout()?;
    let stats = scope.finish();
    assert!(stats.taffy_calls > 0);
    Ok(())
}

#[test]
fn nested_enabled_scope_isolates_real_style_and_taffy_counts() -> Result<(), String> {
    let mut outer = TextMeasurementDiagnosticScope::enter(true);
    let _ = real_style();
    let mut inner = TextMeasurementDiagnosticScope::enter(true);
    real_flex_layout()?;
    let inner_stats = inner.finish();
    assert!(inner_stats.style_calls > 0);
    assert!(inner_stats.taffy_calls > 0);
    let outer_stats = outer.finish();
    assert_eq!(outer_stats.style_calls, 1);
    assert_eq!(outer_stats.taffy_calls, 0);
    Ok(())
}

#[test]
fn disabled_nested_scope_suppresses_real_style_and_taffy_timing() -> Result<(), String> {
    let mut outer = TextMeasurementDiagnosticScope::enter(true);
    let _ = real_style();
    let mut disabled = TextMeasurementDiagnosticScope::enter(false);
    let styled = real_style();
    assert_eq!(styled.color, "#123456");
    real_flex_layout()?;
    assert_eq!(disabled.finish(), TextMeasurementDiagnosticStats::default());
    let outer_stats = outer.finish();
    assert_eq!(outer_stats.style_calls, 1);
    assert_eq!(outer_stats.taffy_calls, 0);
    Ok(())
}

#[test]
fn layout_timing_scope_cleanup_survives_nested_unwind() -> Result<(), String> {
    let result = std::panic::catch_unwind(AssertUnwindSafe(|| -> Result<(), String> {
        let _scope = TextMeasurementDiagnosticScope::enter(true);
        let _ = real_style();
        real_flex_layout()?;
        std::panic::resume_unwind(Box::new("layout diagnostic unwind"));
    }));
    assert!(result.is_err());
    assert!(start_style_timing().is_none());
    assert!(start_taffy_timing().is_none());

    let mut outer = TextMeasurementDiagnosticScope::enter(true);
    let nested_result = std::panic::catch_unwind(AssertUnwindSafe(|| -> Result<(), String> {
        let _inner = TextMeasurementDiagnosticScope::enter(true);
        let _ = real_style();
        real_flex_layout()?;
        std::panic::resume_unwind(Box::new("nested layout diagnostic unwind"));
    }));
    assert!(nested_result.is_err());
    let _ = real_style();
    let stats = outer.finish();
    assert_eq!(stats.style_calls, 1);
    assert_eq!(stats.taffy_calls, 0);
    Ok(())
}

#[test]
fn repeated_finish_does_not_consume_restored_real_layout_timing() -> Result<(), String> {
    let mut outer = TextMeasurementDiagnosticScope::enter(true);
    let mut inner = TextMeasurementDiagnosticScope::enter(true);
    let _ = real_style();
    real_flex_layout()?;
    let inner_stats = inner.finish();
    assert!(inner_stats.style_calls > 0);
    assert!(inner_stats.taffy_calls > 0);
    assert_eq!(inner.finish(), TextMeasurementDiagnosticStats::default());

    let _ = real_style();
    let outer_stats = outer.finish();
    assert_eq!(outer_stats.style_calls, 1);
    assert_eq!(outer_stats.taffy_calls, 0);
    Ok(())
}
