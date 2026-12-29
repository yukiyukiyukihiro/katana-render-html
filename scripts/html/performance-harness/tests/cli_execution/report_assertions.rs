use super::*;

pub(super) fn assert_report(
    report: &Value,
    inputs: &Inputs,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(report["arm"], ARM);
    assert_eq!(report["measurement_executed"], false);
    assert_eq!(report["pair_index"], 37);
    assert_eq!(report["source_sha256"], inputs.fixture_sha);
    assert_eq!(report["operation"], "action-button-toggle");
    assert_eq!(report["sample_count"], 5);
    let samples = report["samples"]
        .as_array()
        .ok_or("missing worker samples")?;
    assert_eq!(samples.len(), 5);
    for (index, sample) in samples.iter().enumerate() {
        assert_sample(sample, index, &inputs.fixture_sha)?;
    }
    assert_provenance(report, inputs)?;
    Ok(())
}

pub(super) fn assert_sample(
    sample: &Value,
    index: usize,
    fixture_sha: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let phases = &sample["phases"];
    let origin = format!("file:///krr-performance/{fixture_sha}.html");
    assert_eq!(sample["sample"], index);
    for phase in ["cold_open", "warm_open", "re_display", "full_y"] {
        assert_frame(&phases[phase]["frame"], &origin)?;
    }
    let bottom = &phases["full_y"];
    assert_eq!(bottom["actual_bottom"], true);
    assert_eq!(bottom["final_scroll_y"], bottom["max_scroll"]);
    assert_eq!(bottom["frame"]["scroll_y"], bottom["max_scroll"]);
    assert!(bottom["max_scroll"].as_f64().ok_or("missing max scroll")? > 0.0);
    assert_interaction(&phases["post_operation"], &origin)?;
    assert_resize(&phases["same_session_resize"], &origin)?;
    assert_generations(phases)?;
    Ok(())
}

fn assert_frame(frame: &Value, origin: &str) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(frame["origin"], origin);
    assert!(
        frame["generation"]
            .as_u64()
            .ok_or("missing frame generation")?
            > 0
    );
    assert!(
        frame["pixel_bytes"]
            .as_u64()
            .ok_or("missing frame pixels")?
            > 0
    );
    assert_eq!(frame["viewport"]["width"], WIDTH);
    assert_eq!(frame["viewport"]["height"], HEIGHT);
    Ok(())
}

fn assert_interaction(operation: &Value, origin: &str) -> Result<(), Box<dyn std::error::Error>> {
    let frame = &operation["measurement"]["frame"];
    assert_frame(frame, origin)?;
    assert_eq!(frame["scroll_y"], 0.0);
    assert_eq!(operation["visual_change_observed"], true);
    assert!(
        operation["generation_after"]
            .as_u64()
            .ok_or("missing operation generation")?
            > operation["generation_before"]
                .as_u64()
                .ok_or("missing prior generation")?
    );
    assert_ne!(operation["pixel_sha_before"], operation["pixel_sha_after"]);
    assert_eq!(
        operation["semantic_state_evidence"]["lane"],
        "existing-html-interaction-regression"
    );
    Ok(())
}

fn assert_resize(resize: &Value, origin: &str) -> Result<(), Box<dyn std::error::Error>> {
    let evidence = &resize["resize_evidence"];
    let frame = &resize["measurement"]["frame"];
    assert_eq!(evidence["real_raster_frame"], true);
    assert_eq!(evidence["from_viewport"]["width"], WIDTH);
    assert!(
        evidence["to_viewport"]["width"]
            .as_u64()
            .ok_or("missing resized width")?
            < u64::from(WIDTH)
    );
    assert_eq!(frame["origin"], origin);
    assert_eq!(frame["viewport"]["width"], evidence["to_viewport"]["width"]);
    assert!(
        frame["pixel_bytes"]
            .as_u64()
            .ok_or("missing resized pixels")?
            > 0
    );
    Ok(())
}

fn assert_generations(phases: &Value) -> Result<(), Box<dyn std::error::Error>> {
    let generations = [
        phases["re_display"]["frame"]["generation"]
            .as_u64()
            .ok_or("missing re-display generation")?,
        phases["full_y"]["frame"]["generation"]
            .as_u64()
            .ok_or("missing full-Y generation")?,
        phases["post_operation"]["generation_after"]
            .as_u64()
            .ok_or("missing interaction generation")?,
        phases["same_session_resize"]["resize_evidence"]["generation_after"]
            .as_u64()
            .ok_or("missing resize generation")?,
    ];
    assert!(generations.windows(2).all(|pair| pair[0] < pair[1]));
    Ok(())
}
