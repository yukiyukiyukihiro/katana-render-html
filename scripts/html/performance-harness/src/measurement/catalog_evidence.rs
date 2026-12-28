use std::fs;

use super::super::operations::CatalogOperations;
use super::super::options::{CatalogOperationPlan, OperationPlan};
use super::super::{hex_digest, HtmlBrowserViewport};

pub(super) fn catalog_condition_report(operation_plan: &OperationPlan) -> serde_json::Value {
    match operation_plan {
        OperationPlan::Legacy(_) => serde_json::Value::Null,
        OperationPlan::Catalog(plan) => serde_json::json!({
            "profile": plan.profile,
            "condition_id": plan.condition_id,
            "case_id": plan.case_id,
            "state": plan.state,
            "operation_kind": plan.operation_kind,
            "operation_evidence_sha256": plan.operation_evidence_sha256,
        }),
    }
}

pub(super) fn validate_sample_input(
    operation_plan: &OperationPlan,
    source_hash: &str,
    viewport: HtmlBrowserViewport,
) -> Result<bool, Box<dyn std::error::Error>> {
    if operation_plan.fixture_sha256() != source_hash {
        return Err("operation plan fixture SHA does not match input".into());
    }
    if let OperationPlan::Catalog(plan) = operation_plan {
        return validate_catalog_evidence(plan, source_hash, viewport);
    }
    Ok(false)
}

fn validate_catalog_evidence(
    plan: &CatalogOperationPlan,
    source_hash: &str,
    viewport: HtmlBrowserViewport,
) -> Result<bool, Box<dyn std::error::Error>> {
    let report = read_catalog_report(plan)?;
    validate_catalog_report_identity(&report, plan, source_hash, viewport)?;
    let evidence = report
        .get("operationEvidence")
        .ok_or("catalog typed operation evidence is missing")?;
    validate_typed_operation_evidence(evidence, plan, source_hash)?;
    validate_catalog_target(evidence, plan)?;
    validate_catalog_operation_stream(plan, evidence)
}

fn read_catalog_report(
    plan: &CatalogOperationPlan,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let path = &plan.operation_evidence_path;
    if path.is_symlink() || path.canonicalize()? != *path {
        return Err("catalog operation evidence path must be a physical file".into());
    }
    let raw = fs::read(path)?;
    if hex_digest(&raw) != plan.operation_evidence_sha256 {
        return Err("catalog operation evidence SHA changed before measurement".into());
    }
    Ok(serde_json::from_slice(&raw)?)
}

#[path = "catalog_evidence_identity.rs"]
mod identity;
use identity::validate_catalog_report_identity;

fn validate_typed_operation_evidence(
    evidence: &serde_json::Value,
    plan: &CatalogOperationPlan,
    source_hash: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if evidence.get("schema").and_then(serde_json::Value::as_str)
        != Some("krr-html84-operation-evidence-v1")
        || evidence.get("kind").and_then(serde_json::Value::as_str)
            != Some(plan.operation_kind.as_str())
        || evidence
            .get("sourceSha256Before")
            .and_then(serde_json::Value::as_str)
            != Some(source_hash)
        || evidence
            .get("sourceSha256After")
            .and_then(serde_json::Value::as_str)
            != Some(source_hash)
    {
        return Err("catalog operation evidence contract differs".into());
    }
    Ok(())
}

fn validate_catalog_target(
    evidence: &serde_json::Value,
    plan: &CatalogOperationPlan,
) -> Result<(), Box<dyn std::error::Error>> {
    let target = evidence
        .get("target")
        .ok_or("catalog operation target evidence is missing")?;
    if target.get("visible").and_then(serde_json::Value::as_bool) != Some(true)
        || target
            .get("nodeId")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0)
            == 0
        || plan.target_selector.as_deref().is_some_and(|selector| {
            target.get("selector").and_then(serde_json::Value::as_str) != Some(selector)
        })
    {
        return Err("catalog operation target evidence differs".into());
    }
    Ok(())
}

fn validate_catalog_operation_stream(
    plan: &CatalogOperationPlan,
    evidence: &serde_json::Value,
) -> Result<bool, Box<dyn std::error::Error>> {
    if CatalogOperations::is_static(plan) {
        if !plan.operation_stream.is_empty() {
            return Err("catalog operation stream does not match its finite operation kind".into());
        }
        return Ok(false);
    }
    if CatalogOperations::is_settled_timer(plan, evidence) {
        return Ok(true);
    }
    if CatalogOperations::is_settled_resource(plan, evidence) {
        return Ok(true);
    }
    if plan.operation_stream.is_empty() {
        return Err("catalog operation stream does not match its finite operation kind".into());
    }
    Ok(false)
}

#[cfg(test)]
#[path = "catalog_evidence_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "catalog_evidence_path_tests.rs"]
mod path_tests;

#[cfg(test)]
#[path = "catalog_evidence_target_tests.rs"]
mod target_tests;

#[cfg(test)]
#[path = "catalog_evidence_test_support.rs"]
mod test_support;
