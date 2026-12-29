use super::*;

#[test]
fn validates_settled_catalog_operation_kinds_through_sample_input(
) -> Result<(), Box<dyn std::error::Error>> {
    let source_hash = fixture_source_hash()?;
    for (kind, step) in [
        (
            "script-await-timer-microtask",
            json!({
                "kind": "host-time-advance", "elapsedMs": 0, "timerRan": false,
                "microtaskCheckpoint": "runtime-advance-timers", "stateBefore": "ready",
                "stateAfter": "ready", "fixtureStateVerified": true
            }),
        ),
        (
            "script-await-resource-font",
            json!({
                "kind": "session-load-settled-resource-state",
                "stateBefore": "ready", "stateAfter": "ready"
            }),
        ),
    ] {
        let report = settled_report(&source_hash, kind, step);
        let case = case_with_report(report, &source_hash, kind)?;
        assert!(validate_sample_input(
            &case.plan,
            &case.source_hash,
            case.viewport
        )?);
    }
    Ok(())
}

#[test]
fn rejects_catalog_streams_inconsistent_with_operation_kind(
) -> Result<(), Box<dyn std::error::Error>> {
    let source_hash = fixture_source_hash()?;
    for (kind, has_stream) in [
        (STATIC_OPERATION_KIND, true),
        (DYNAMIC_OPERATION_KIND, false),
    ] {
        let mut case = case_with_report(operation_report(&source_hash, kind), &source_hash, kind)?;
        if let OperationPlan::Catalog(plan) = &mut case.plan {
            plan.operation_stream = stream_for(has_stream);
        }
        let error = validate_sample_input(&case.plan, &case.source_hash, case.viewport)
            .err()
            .ok_or("operation kind and stream mismatch must be rejected")?;
        assert_eq!(
            error.to_string(),
            "catalog operation stream does not match its finite operation kind",
            "kind={kind}, has_stream={has_stream}"
        );
    }
    Ok(())
}

pub(super) fn stream_for(has_stream: bool) -> Vec<CatalogInput> {
    if has_stream {
        vec![CatalogInput::Scroll {
            delta_x: 0.0,
            delta_y: 1.0,
        }]
    } else {
        Vec::new()
    }
}
