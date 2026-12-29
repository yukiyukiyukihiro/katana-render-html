use super::*;

#[test]
fn nested_one_axis_clip_preserves_visible_pixels_click_bounds_and_observer_state() -> TestResult {
    for case in CASES {
        for scale in [1.0_f32, 2.0_f32] {
            let mut session = open_axis_case(&case, scale)?;
            session
                .refresh_frame()
                .map_err(|error| format!("{}: refresh: {error}", case.name))?;
            assert_axis_metrics(&session, &case)?;
            assert_axis_pixels(&session, &case)?;
            assert_axis_observers(&session, &case)?;
            dispatch_click(
                &mut session,
                case.click_left as f32 + CLICK_OFFSET,
                case.click_top as f32 + CLICK_OFFSET,
                scale,
            )?;
            assert_eq!(
                pixel_at_content_css(
                    &session,
                    VIEWPORT_WIDTH - OBSERVER_PIXEL_X,
                    VIEWPORT_HEIGHT - OBSERVER_PIXEL_Y,
                )?,
                BLUE,
                "{} DPR {scale}: hit testing must block the clipped-axis target",
                case.name
            );
        }
    }
    Ok(())
}

fn assert_axis_metrics(session: &HtmlBrowserSession, case: &AxisCase) -> TestResult {
    let (_, metrics) = session
        .latest_frame_with_metrics()
        .ok_or_else(|| format!("{}: frame and metrics must be paired", case.name))?;
    assert_eq!(metrics.viewport_width, VIEWPORT_WIDTH, "{}", case.name);
    assert_eq!(metrics.viewport_height, VIEWPORT_HEIGHT, "{}", case.name);
    assert_content_metrics(metrics, case)?;
    assert_visible_axis_ratio(metrics, case)
}

fn assert_content_metrics(
    metrics: &super::super::super::HtmlBrowserScrollMetrics,
    case: &AxisCase,
) -> TestResult {
    assert_eq!(
        metrics.content_width, case.expected_content_width,
        "{}",
        case.name
    );
    assert_eq!(
        metrics.content_height, case.expected_content_height,
        "{}",
        case.name
    );
    Ok(())
}

fn assert_visible_axis_ratio(
    metrics: &super::super::super::HtmlBrowserScrollMetrics,
    case: &AxisCase,
) -> TestResult {
    let (viewport_extent, visible_extent) = if case.overflow_x == "clip" {
        (metrics.viewport_height, metrics.content_height)
    } else {
        (metrics.viewport_width, metrics.content_width)
    };
    assert_eq!(
        viewport_extent / visible_extent,
        case.visible_axis_ratio,
        "{}",
        case.name
    );
    Ok(())
}

fn assert_axis_pixels(session: &HtmlBrowserSession, case: &AxisCase) -> TestResult {
    assert_eq!(
        pixel_at_content_css(
            session,
            case.visible_pixel.0 as f32,
            case.visible_pixel.1 as f32
        )?,
        RED,
        "{}: visible-axis overflow must remain painted past the rounded parent",
        case.name
    );
    assert_eq!(
        pixel_at_content_css(
            session,
            case.clipped_pixel.0 as f32,
            case.clipped_pixel.1 as f32
        )?,
        WHITE,
        "{}: clipped-axis overflow must not paint past the parent",
        case.name
    );
    Ok(())
}

fn assert_axis_observers(session: &HtmlBrowserSession, case: &AxisCase) -> TestResult {
    let diagnostics = observer_diagnostics(session)?;
    assert_eq!(
        pixel_at_content_css(
            session,
            OBSERVER_PIXEL_X,
            VIEWPORT_HEIGHT - OBSERVER_PIXEL_Y
        )?,
        LIME,
        "{}: child IO ratio should be {} after active-axis clipping; diagnostics={diagnostics}",
        case.name,
        case.expected_intersection_ratio
    );
    assert_eq!(
        pixel_at_content_css(session, OBSERVER_PIXEL_X, OBSERVER_PIXEL_Y)?,
        LIME,
        "{}: IntersectionObserver must keep the visible-axis target active",
        case.name
    );
    assert_eq!(
        pixel_at_content_css(session, CLICK_STATE_X, OBSERVER_PIXEL_Y)?,
        MAGENTA,
        "{}: IntersectionObserver must exclude the clipped-axis target",
        case.name
    );
    Ok(())
}

fn observer_diagnostics(session: &HtmlBrowserSession) -> TestResult<String> {
    let ratio = pixel_at_content_css(session, VIEWPORT_WIDTH - RATIO_DEBUG_X, DEBUG_Y)?;
    let intersection =
        pixel_at_content_css(session, VIEWPORT_WIDTH - INTERSECTION_DEBUG_X, DEBUG_Y)?;
    let root = pixel_at_content_css(session, VIEWPORT_WIDTH - ROOT_DEBUG_X, DEBUG_Y)?;
    Ok(format!(
        "ratioRgb={ratio:?}, intersectionRgb={intersection:?}, rootRgb={root:?}"
    ))
}
