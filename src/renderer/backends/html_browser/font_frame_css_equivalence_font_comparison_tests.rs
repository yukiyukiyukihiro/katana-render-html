use super::*;

pub(super) fn assert_weighted_span_records(audit: &serde_json::Value) -> Result<(), String> {
    let trees = audit["finalGlyphTrees"]
        .as_array()
        .ok_or_else(|| "final glyph tree evidence is absent".to_owned())?;
    for weight in [NORMAL_WEIGHT, BOLD_WEIGHT] {
        let expected_family = resolved_family_name(audit, weight)?;
        let found = final_span_has_weighted_glyph(trees, weight, &expected_family);
        if !found {
            return Err(format!(
                "no uniquely paired final glyph span for weight {weight}"
            ));
        }
    }
    Ok(())
}

fn final_span_has_weighted_glyph(
    trees: &[serde_json::Value],
    weight: u64,
    expected_family: &str,
) -> bool {
    trees.iter().any(|tree| {
        tree["textSpans"].as_array().is_some_and(|spans| {
            spans.iter().any(|span| {
                span["requestAssociation"] == "unique_text_match"
                    && span["requested"]["weight"] == weight
                    && span["requested"]["families"]
                        .as_array()
                        .is_some_and(|families| {
                            families.contains(&serde_json::json!(expected_family))
                        })
                    && span["glyphCount"].as_u64().is_some_and(|count| count > 0)
                    && span["faces"]
                        .as_array()
                        .is_some_and(|faces| !faces.is_empty())
            })
        })
    })
}

fn resolved_family_name(audit: &serde_json::Value, weight: u64) -> Result<String, String> {
    audit["htmlFontMarkups"]
        .as_array()
        .and_then(|markups| {
            markups.iter().find(|row| {
                row["computedWeight"] == weight && row["resolvedRunStatus"] == "resolved"
            })
        })
        .and_then(|row| row["runFamilies"].as_array())
        .and_then(|families| families.first())
        .and_then(serde_json::Value::as_str)
        .map(|family| format!("Named({family:?})"))
        .ok_or_else(|| format!("no resolved HTML family for weight {weight}"))
}

pub(super) fn record_family_comparison(
    audit: &mut serde_json::Value,
    control_audit: &serde_json::Value,
) -> Option<bool> {
    let weights = [NORMAL_WEIGHT, BOLD_WEIGHT].map(|weight| {
        let original = selector_family_for_weight(audit, weight);
        let control = selector_family_for_weight(control_audit, weight);
        serde_json::json!({"weight": weight, "originalStyleBlock": original, "inlineControl": control, "matches": original == control})
    });
    let all_match = weights.iter().all(|entry| entry["matches"] == true);
    let complete = weights
        .iter()
        .all(|entry| !entry["originalStyleBlock"].is_null() && !entry["inlineControl"].is_null());
    audit["familyComparison"] = serde_json::json!({"byWeight": weights, "allMatch": all_match});
    complete.then_some(all_match)
}

pub(super) fn rgba_comparison(
    original: &crate::HtmlBrowserSession,
    control: &crate::HtmlBrowserSession,
) -> serde_json::Value {
    let original_pixels = original.latest_frame().map(|frame| frame.pixels.as_slice());
    let control_pixels = control.latest_frame().map(|frame| frame.pixels.as_slice());
    let original_sha = original_pixels.map(ProbeIo::sha256);
    let control_sha = control_pixels.map(ProbeIo::sha256);
    serde_json::json!({
        "originalSha256": original_sha,
        "inlineControlSha256": control_sha,
        "equal": original_pixels.zip(control_pixels).is_some_and(|(left, right)| left == right),
    })
}

fn selector_family_for_weight(audit: &serde_json::Value, weight: u64) -> Option<serde_json::Value> {
    audit["selectorEvents"]
        .as_array()?
        .iter()
        .find(|event| event["stage"] == "selector" && event["weight"] == weight)?
        .get("families")
        .cloned()
}
