use super::*;

pub(super) fn validate_scroll_coverage(
    scrolls: &[Scroll],
    maximum: f32,
    viewport_height: f32,
) -> TestResult {
    let mut positions: Vec<_> = scrolls.iter().map(|scroll| scroll.actual).collect();
    positions.sort_by(f32::total_cmp);
    let Some((first, remaining)) = positions.split_first() else {
        return Err("manifest scrolls missing".into());
    };
    let last = remaining.last().unwrap_or(first);
    if first.abs() >= SCROLL_COVERAGE_EPSILON || (last - maximum).abs() >= SCROLL_COVERAGE_EPSILON {
        return Err("manifest scroll coverage lacks top or bottom".into());
    }
    let gap_limit = viewport_height * SCROLL_COVERAGE_STEP_RATIO + SCROLL_COVERAGE_EPSILON;
    if positions
        .windows(2)
        .any(|pair| pair[1] - pair[0] > gap_limit)
    {
        return Err("manifest scroll coverage gap".into());
    }
    Ok(())
}

fn coverage_samples(samples: &[(f32, f32)]) -> Vec<Scroll> {
    samples
        .iter()
        .map(|(requested, actual)| Scroll {
            requested: *requested,
            actual: *actual,
        })
        .collect()
}

#[test]
fn full_scroll_diagnostic_accepts_contiguous_scroll_coverage() -> TestResult {
    let samples = coverage_samples(&[
        (0.0, 0.0),
        (COVERAGE_TEST_STEP, COVERAGE_TEST_STEP),
        (COVERAGE_TEST_INTERIOR_END, COVERAGE_TEST_INTERIOR_END),
        (COVERAGE_TEST_MAX_SCROLL_Y, COVERAGE_TEST_MAX_SCROLL_Y),
    ]);
    assert!(
        validate_scroll_coverage(
            &samples,
            COVERAGE_TEST_MAX_SCROLL_Y,
            COVERAGE_TEST_VIEWPORT_HEIGHT,
        )
        .is_ok()
    );
    Ok(())
}

#[test]
fn full_scroll_diagnostic_accepts_interval_at_limit() -> TestResult {
    let at_limit = coverage_samples(&[
        (0.0, 0.0),
        (
            COVERAGE_TEST_STEP + SCROLL_COVERAGE_EPSILON,
            COVERAGE_TEST_STEP + SCROLL_COVERAGE_EPSILON,
        ),
        (COVERAGE_TEST_INTERIOR_END, COVERAGE_TEST_INTERIOR_END),
        (COVERAGE_TEST_MAX_SCROLL_Y, COVERAGE_TEST_MAX_SCROLL_Y),
    ]);
    assert!(
        validate_scroll_coverage(
            &at_limit,
            COVERAGE_TEST_MAX_SCROLL_Y,
            COVERAGE_TEST_VIEWPORT_HEIGHT,
        )
        .is_ok()
    );
    Ok(())
}

#[test]
fn full_scroll_diagnostic_accepts_repeated_actual_bottom() -> TestResult {
    let bottom = COVERAGE_TEST_MAX_SCROLL_Y;
    let samples = coverage_samples(&[
        (0.0, 0.0),
        (COVERAGE_TEST_STEP, COVERAGE_TEST_STEP),
        (COVERAGE_TEST_INTERIOR_END, COVERAGE_TEST_INTERIOR_END),
        (bottom, bottom),
        (COVERAGE_TEST_PAST_BOTTOM_REQUEST, bottom),
    ]);
    assert!(validate_scroll_coverage(&samples, bottom, COVERAGE_TEST_VIEWPORT_HEIGHT,).is_ok());
    Ok(())
}

#[test]
fn full_scroll_diagnostic_rejects_missing_scroll_coverage_bounds() -> TestResult {
    let max = COVERAGE_TEST_MAX_SCROLL_Y;
    let height = COVERAGE_TEST_VIEWPORT_HEIGHT;
    assert!(validate_scroll_coverage(&[], max, height).is_err());
    let no_top = coverage_samples(&[
        (COVERAGE_TEST_NONZERO_TOP, COVERAGE_TEST_NONZERO_TOP),
        (COVERAGE_TEST_STEP, COVERAGE_TEST_STEP),
        (COVERAGE_TEST_INTERIOR_END, COVERAGE_TEST_INTERIOR_END),
        (COVERAGE_TEST_PAST_BOTTOM_REQUEST, max),
    ]);
    assert!(validate_scroll_coverage(&no_top, max, height).is_err());
    let no_bottom = coverage_samples(&[
        (0.0, 0.0),
        (COVERAGE_TEST_STEP, COVERAGE_TEST_STEP),
        (COVERAGE_TEST_INTERIOR_END, COVERAGE_TEST_INTERIOR_END),
        (COVERAGE_TEST_NEAR_BOTTOM, COVERAGE_TEST_NEAR_BOTTOM),
    ]);
    assert!(validate_scroll_coverage(&no_bottom, max, height).is_err());
    Ok(())
}

#[test]
fn full_scroll_diagnostic_rejects_interior_scroll_coverage_gaps() -> TestResult {
    let gap = coverage_samples(&[
        (0.0, 0.0),
        (COVERAGE_TEST_GAP_START, COVERAGE_TEST_GAP_START),
        (COVERAGE_TEST_INTERIOR_END, COVERAGE_TEST_INTERIOR_END),
        (
            COVERAGE_TEST_PAST_BOTTOM_REQUEST,
            COVERAGE_TEST_MAX_SCROLL_Y,
        ),
    ]);
    assert!(
        validate_scroll_coverage(
            &gap,
            COVERAGE_TEST_MAX_SCROLL_Y,
            COVERAGE_TEST_VIEWPORT_HEIGHT,
        )
        .is_err()
    );
    Ok(())
}
