use super::*;

#[test]
fn probe_child_rejects_a_successful_process_that_selected_no_test() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    let resource_path = temp.path().join("captured-font.body");
    fs::write(&resource_path, b"font response").map_err(|error| error.to_string())?;
    let request = request_with_resource(resource_path);
    let output = temp.path().join("missing-response.json");
    let error = run_probe_child(&request, &output, "krr::no_such_probe_test")
        .err()
        .ok_or("a child with no matching test was accepted")?;
    assert!(error.starts_with("read response:"));
    assert!(!output.exists());
    let written =
        fs::read(output.with_extension("request.json")).map_err(|error| error.to_string())?;
    let expected = serde_json::to_vec(&request).map_err(|error| error.to_string())?;
    assert_eq!(written, expected);
    Ok(())
}

#[test]
fn probe_child_reports_a_process_launch_error_without_a_response()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = TempDirectory::new()?;
    let resource_path = temp.path().join("captured-font.body");
    fs::write(&resource_path, b"font response")?;
    let request = request_with_resource(resource_path);
    let output = temp.path().join("response.json");
    let error = run_probe_child(&request, &output, "invalid\0test-name")
        .err()
        .ok_or("the process accepted an argument containing NUL")?;
    assert!(error.starts_with("run ignored font probe:"), "{error}");
    assert_eq!(
        fs::read(output.with_extension("request.json"))?,
        serde_json::to_vec(&request)?
    );
    assert!(!output.exists());
    Ok(())
}

#[cfg(unix)]
#[test]
fn probe_child_does_not_write_through_a_dangling_request_link() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    let output = temp.path().join("response.json");
    let request_path = output.with_extension("request.json");
    let target = temp.path().join("uncreated-request.json");
    std::os::unix::fs::symlink(&target, &request_path).map_err(|error| error.to_string())?;

    let request = request_with_resource(temp.path().join("font.body"));
    let error = run_probe_child(&request, &output, super::super::PROBE_TEST)
        .err()
        .ok_or("probe accepted a dangling request link")?;
    assert!(error.starts_with("write request:"));
    assert!(!target.exists());
    assert!(!output.exists());
    assert_eq!(
        fs::read_link(request_path).map_err(|error| error.to_string())?,
        target
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn probe_child_does_not_write_through_a_dangling_response_link()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = TempDirectory::new()?;
    let resource = temp.path().join("captured-font.body");
    fs::write(&resource, b"font response")?;
    let request = request_with_resource(resource);
    let output = temp.path().join("response.json");
    let target = temp.path().join("uncreated-response.json");
    std::os::unix::fs::symlink(&target, &output)?;
    let error = run_probe_child(&request, &output, super::super::PROBE_TEST)
        .err()
        .ok_or("probe accepted a dangling response link")?;
    assert!(error.starts_with("ignored font probe failed with status Some("));
    assert!(output.with_extension("request.json").is_file());
    assert!(!target.exists());
    assert_eq!(fs::read_link(output)?, target);
    Ok(())
}

#[test]
fn single_capture_propagates_a_real_probe_child_validation_failure() -> Result<(), String> {
    let (_temp, _database, selected) = physical_font_fixture()?;
    let error = probe_single_capture("", selected, Vec::new())
        .err()
        .ok_or("empty condition ID was accepted")?;
    assert!(error.starts_with("ignored font probe failed with status Some("));
    Ok(())
}
