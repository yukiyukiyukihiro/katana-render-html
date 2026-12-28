use super::{CatalogOperationPlan, HtmlBrowserViewport};

pub(super) fn validate_catalog_report_identity(
    report: &serde_json::Value,
    plan: &CatalogOperationPlan,
    source_hash: &str,
    viewport: HtmlBrowserViewport,
) -> Result<(), Box<dyn std::error::Error>> {
    let observed_viewport = report
        .get("viewport")
        .ok_or("catalog operation report viewport is missing")?;
    if !report_has_observed_identity(report, plan, source_hash)
        || !report_has_requested_viewport(observed_viewport, viewport)
    {
        return Err("catalog operation evidence status or identity differs".into());
    }
    Ok(())
}

fn report_has_observed_identity(
    report: &serde_json::Value,
    plan: &CatalogOperationPlan,
    source_hash: &str,
) -> bool {
    report.get("status").and_then(serde_json::Value::as_str) == Some("observed")
        && report.get("unknownReason").is_none()
        && report
            .get("conditionId")
            .and_then(serde_json::Value::as_str)
            == Some(plan.condition_id.as_str())
        && report.get("caseId").and_then(serde_json::Value::as_str) == Some(plan.case_id.as_str())
        && report
            .get("boundaryState")
            .and_then(serde_json::Value::as_str)
            == Some(plan.state.as_str())
        && report
            .get("operationKind")
            .and_then(serde_json::Value::as_str)
            == Some(plan.operation_kind.as_str())
        && report.get("htmlSha256").and_then(serde_json::Value::as_str) == Some(source_hash)
        && report
            .get("binarySha256")
            .and_then(serde_json::Value::as_str)
            == Some(plan.evidence_binary_sha256.as_str())
}

fn report_has_requested_viewport(
    observed_viewport: &serde_json::Value,
    viewport: HtmlBrowserViewport,
) -> bool {
    let Some(observed_viewport) = observed_viewport.as_object() else {
        return false;
    };
    let width = observed_viewport
        .get("width")
        .and_then(serde_json::Value::as_u64);
    let height = observed_viewport
        .get("height")
        .and_then(serde_json::Value::as_u64);
    let scale = observed_viewport
        .get("scale")
        .and_then(serde_json::Value::as_f64);
    width == Some(u64::from(viewport.width))
        && height == Some(u64::from(viewport.height))
        && scale == Some(f64::from(viewport.device_scale_factor))
}
