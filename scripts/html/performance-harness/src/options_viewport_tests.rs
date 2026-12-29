use super::*;

#[test]
fn parse_options_accepts_catalog_plan_with_matching_viewport(
) -> Result<(), Box<dyn std::error::Error>> {
    let parsed = parse_catalog_plan(crate::test_support::TestSupport::catalog_test_plan(), false)?;
    let OperationPlan::Catalog(plan) = parsed.operation_plan else {
        return Err("catalog operation was decoded as legacy".into());
    };
    assert_eq!(plan.condition_id, "async/expected-state/1280x900@1");
    assert_eq!(plan.operation_kind, "script-await-timer-microtask");
    assert_eq!(
        (plan.viewport.width, plan.viewport.height),
        (parsed.width, parsed.height)
    );
    assert_eq!(plan.viewport.scale, parsed.scale);
    assert_eq!(parsed.input, PathBuf::from("input.html"));
    assert_eq!(parsed.output, PathBuf::from("result.json"));
    Ok(())
}

#[test]
fn parse_options_accepts_legacy_plan_without_catalog_viewport(
) -> Result<(), Box<dyn std::error::Error>> {
    let plan = json!({
        "fixture_sha256": "legacy",
        "operation": "click",
        "x": 1.0,
        "y": 2.0,
        "expected_dom_state_path": "state.json",
        "expected_dom_state_sha256": "state"
    });
    let parsed = parse_catalog_plan(plan, false)?;
    let OperationPlan::Legacy(plan) = parsed.operation_plan else {
        return Err("legacy operation was decoded as catalog".into());
    };
    assert_eq!(plan.operation, "click");
    assert_eq!(plan.expected_dom_state_path, PathBuf::from("state.json"));
    assert_eq!(plan.expected_dom_state_sha256, "state");
    assert_eq!((plan.x, plan.y), (1.0, 2.0));
    Ok(())
}
