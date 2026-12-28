use super::*;

fn u32_field(value: &Value, name: &str) -> TestResult<u32> {
    u32::try_from(
        value[name]
            .as_u64()
            .ok_or_else(|| format!("manifest {name} missing"))?,
    )
    .map_err(to_string)
}

pub(super) fn read_spec(path: &Path) -> TestResult<Spec> {
    let bytes = fs::read(path).map_err(to_string)?;
    let value: Value = serde_json::from_slice(&bytes).map_err(to_string)?;
    if value["htmlSha256"] != HTML_SHA256 {
        return Err(format!("manifest source SHA mismatch: {}", path.display()));
    }
    let (width, height, scale, expected) = manifest_viewport(&value)?;
    let max_scroll_y = finite_nonnegative(&value["maxScrollY"], "maxScrollY")?;
    let scrolls = manifest_scrolls(&value, expected)?;
    validate_scroll_clamping(&scrolls, max_scroll_y)?;
    validate_scroll_coverage(&scrolls, max_scroll_y, height as f32)?;
    if (scrolls.last().ok_or("manifest scrolls missing")?.actual - max_scroll_y).abs() >= 0.01 {
        return Err("manifest bottom scroll mismatch".into());
    }
    Ok(Spec {
        path: path.to_owned(),
        sha: sha256(&bytes),
        html_path: value["htmlPath"]
            .as_str()
            .ok_or("manifest htmlPath missing")?
            .to_owned(),
        width,
        height,
        scale,
        max_scroll_y,
        scrolls,
    })
}

fn manifest_viewport(value: &Value) -> TestResult<(u32, u32, f32, usize)> {
    let viewport = &value["viewport"];
    let width = u32_field(viewport, "width")?;
    let height = u32_field(viewport, "height")?;
    let scale = finite_nonnegative(&viewport["scale"], "manifest scale")?;
    let expected = match (width, height, scale) {
        (1280, 900, 1.0) => 28,
        (960, 720, 1.0) => 32,
        (620, 900, 1.0) => 31,
        _ => return Err("unexpected manifest viewport".into()),
    };
    Ok((width, height, scale, expected))
}

fn manifest_scrolls(value: &Value, expected: usize) -> TestResult<Vec<Scroll>> {
    let values = value["scrolls"]
        .as_array()
        .ok_or("manifest scrolls missing")?;
    if values.len() != expected {
        return Err("manifest scroll count mismatch".into());
    }
    values
        .iter()
        .map(|v| {
            let requested = finite_nonnegative(&v["requested"], "requested")?;
            let actual = finite_nonnegative(&v["actual"], "actual")?;
            Ok(Scroll { requested, actual })
        })
        .collect()
}

fn finite_nonnegative(value: &Value, name: &str) -> TestResult<f32> {
    let number = value.as_f64().ok_or_else(|| format!("{name} missing"))?;
    let result = number as f32;
    if !number.is_finite() || !result.is_finite() || result < 0.0 {
        return Err(format!("invalid {name}"));
    }
    Ok(result)
}

fn validate_scroll_clamping(scrolls: &[Scroll], maximum: f32) -> TestResult {
    for scroll in scrolls {
        if (scroll.actual - scroll.requested.min(maximum)).abs() >= 0.01 {
            return Err("manifest scroll clamp mismatch".into());
        }
    }
    Ok(())
}

pub(super) fn validate_unique_scrolls(scrolls: &[Scroll]) -> TestResult {
    let mut seen = HashSet::new();
    for scroll in scrolls {
        if !seen.insert(scroll.requested.to_bits()) {
            return Err("duplicate manifest request".into());
        }
    }
    Ok(())
}

#[test]
fn full_scroll_diagnostic_rejects_manifest_contract_errors() {
    let valid = json!({"viewport": {"width": 1280, "height": 900, "scale": 1.0}});
    assert!(manifest_viewport(&valid).is_ok());
    let wrong_viewport = json!({"viewport": {"width": 1279, "height": 900, "scale": 1.0}});
    assert!(manifest_viewport(&wrong_viewport).is_err());
    let overflow = json!({"viewport": {"width": u64::MAX, "height": 900, "scale": 1.0}});
    assert!(manifest_viewport(&overflow).is_err());
    let missing = json!({"scrolls": []});
    assert!(manifest_scrolls(&missing, 28).is_err());
    let invalid = json!({"scrolls": [{"requested": -1.0, "actual": 0.0}]});
    assert!(manifest_scrolls(&invalid, 1).is_err());
    let duplicate = [
        Scroll {
            requested: 0.0,
            actual: 0.0,
        },
        Scroll {
            requested: 0.0,
            actual: 0.0,
        },
    ];
    assert!(validate_unique_scrolls(&duplicate).is_err());
}

#[test]
fn full_scroll_distinct_bottom_requests_remain_required_cases() -> TestResult {
    let scrolls = [
        Scroll {
            requested: 6050.0,
            actual: 6050.0,
        },
        Scroll {
            requested: 1_000_000_000.0,
            actual: 6050.0,
        },
    ];
    validate_unique_scrolls(&scrolls)?;
    validate_scroll_clamping(&scrolls, 6050.0)?;
    assert!(validate_scroll_clamping(&scrolls, 6049.0).is_err());
    Ok(())
}
