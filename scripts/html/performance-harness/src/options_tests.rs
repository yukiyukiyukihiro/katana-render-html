#![cfg(test)]

use super::{parse_options, required_number, worker_sample};
use super::{LegacyOperationPlan, OperationPlan};
use serde_json::json;
use std::{ffi::OsString, fs, iter, path::PathBuf};

fn parse_catalog_plan(
    plan: serde_json::Value,
    trailing: bool,
) -> Result<super::Options, Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let plan_path = directory.path().join("plan.json");
    fs::write(&plan_path, serde_json::to_vec(&plan)?)?;
    let mut args = vec![
        OsString::from("input.html"),
        OsString::from("result.json"),
        plan_path.into_os_string(),
        OsString::from("1280"),
        OsString::from("900"),
        OsString::from("1"),
    ];
    if trailing {
        args.push(OsString::from("unexpected"));
    }
    parse_options(args.into_iter())
}

fn legacy_plan() -> OperationPlan {
    OperationPlan::Legacy(LegacyOperationPlan {
        fixture_sha256: "legacy".into(),
        operation: "click".into(),
        x: 1.0,
        y: 2.0,
        expected_dom_state_path: PathBuf::from("state.json"),
        expected_dom_state_sha256: "state".into(),
    })
}

fn catalog_model() -> Result<OperationPlan, Box<dyn std::error::Error>> {
    Ok(OperationPlan::Catalog(serde_json::from_value(
        crate::test_support::TestSupport::catalog_test_plan(),
    )?))
}

#[test]
fn operation_plan_accessors_preserve_legacy_and_catalog_contracts(
) -> Result<(), Box<dyn std::error::Error>> {
    let legacy = legacy_plan();
    let catalog = catalog_model()?;
    assert_eq!(legacy.fixture_sha256(), "legacy");
    assert_eq!(legacy.operation(), "click");
    assert_eq!(legacy.expected_dom_state_sha256(), "state");
    assert_eq!(catalog.fixture_sha256(), "a".repeat(64));
    assert_eq!(catalog.operation(), "script-await-timer-microtask");
    assert_eq!(catalog.expected_dom_state_sha256(), "");
    Ok(())
}

#[test]
fn parse_options_accepts_catalog_and_rejects_bounded_drift(
) -> Result<(), Box<dyn std::error::Error>> {
    let parsed = parse_catalog_plan(crate::test_support::TestSupport::catalog_test_plan(), false)?;
    assert_eq!(
        parsed.operation_plan.operation(),
        "script-await-timer-microtask"
    );
    let trailing = parse_error(crate::test_support::TestSupport::catalog_test_plan(), true)?;
    assert_eq!(trailing, "unexpected trailing argument");
    for (label, field, value) in [
        ("profile", "profile", json!("wrong-profile")),
        ("identity", "conditionId", json!("")),
        (
            "viewport",
            "viewport",
            json!({"width": 640, "height": 900, "scale": 1.0}),
        ),
    ] {
        assert_catalog_drift_rejected(label, field, value)?;
    }
    Ok(())
}

fn assert_catalog_drift_rejected(
    label: &str,
    field: &str,
    value: serde_json::Value,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut plan = crate::test_support::TestSupport::catalog_test_plan();
    plan[field] = value;
    let error = parse_error(plan, false)?;
    assert_eq!(
        error, "catalog operation plan does not match the worker viewport",
        "{label}"
    );
    Ok(())
}

fn parse_error(
    plan: serde_json::Value,
    trailing: bool,
) -> Result<String, Box<dyn std::error::Error>> {
    match parse_catalog_plan(plan, trailing) {
        Ok(_) => Err("invalid catalog plan was accepted".into()),
        Err(error) => Ok(error.to_string()),
    }
}

#[path = "options_viewport_tests.rs"]
mod viewport;

#[test]
fn parse_options_rejects_missing_required_paths() -> Result<(), Box<dyn std::error::Error>> {
    for (arguments, expected) in [
        (vec![], "input HTML is required"),
        (vec!["input.html"], "output JSON is required"),
        (
            vec!["input.html", "output.json"],
            "operation plan is required",
        ),
    ] {
        let error = parse_options(arguments.into_iter().map(OsString::from))
            .err()
            .ok_or("missing path was accepted")?;
        assert_eq!(error.to_string(), expected);
    }
    Ok(())
}

fn arguments_with_plan(plan: &std::path::Path, width: &str) -> impl Iterator<Item = OsString> {
    vec![
        OsString::from("input.html"),
        OsString::from("output.json"),
        plan.as_os_str().to_owned(),
        OsString::from(width),
        OsString::from("900"),
        OsString::from("1"),
    ]
    .into_iter()
}

#[test]
fn parse_options_rejects_invalid_viewport_before_reading_missing_plan(
) -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let missing_plan = directory.path().join("missing-plan.json");
    let viewport_error = parse_options(arguments_with_plan(&missing_plan, "0"))
        .err()
        .ok_or("zero-width viewport was accepted")?;
    assert_eq!(
        viewport_error.to_string(),
        "browser viewport dimensions must be non-zero"
    );
    let plan_error = parse_options(arguments_with_plan(&missing_plan, "1280"))
        .err()
        .ok_or("missing plan was accepted")?;
    assert_eq!(
        plan_error
            .downcast_ref::<std::io::Error>()
            .map(|error| error.kind()),
        Some(std::io::ErrorKind::NotFound)
    );
    Ok(())
}

#[test]
fn parse_options_rejects_malformed_plan_json() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let malformed = directory.path().join("malformed-plan.json");
    fs::write(&malformed, b"{not-json")?;
    let error = parse_options(arguments_with_plan(&malformed, "1280"))
        .err()
        .ok_or("malformed plan was accepted")?;
    assert!(error.downcast_ref::<serde_json::Error>().is_some());
    Ok(())
}

#[path = "options_worker_tests.rs"]
mod worker;
