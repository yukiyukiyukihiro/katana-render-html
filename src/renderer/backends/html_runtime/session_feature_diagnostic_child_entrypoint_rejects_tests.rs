use super::*;

#[test]
fn diagnostic_entrypoint_skips_when_input_is_not_requested() -> Result<(), String> {
    require_child_success(run_without_input(None)?, "diagnostic no-op child")?;
    Ok(())
}

#[test]
fn diagnostic_entrypoint_rejects_missing_input_path() -> Result<(), String> {
    let root = workspace()?;
    let missing = root.join("missing-fixture.html");
    let expected_error = expected_canonicalize_error(&missing)?;
    let child = run_without_input(Some(&missing))?;
    let context = format!("{TEST_NAME}: missing input path");
    assert_child_failure(child, &context, &[&expected_error])?;
    assert!(!root.join("feature.json").exists());
    std::fs::remove_dir_all(root).map_err(test_error)?;
    Ok(())
}

#[test]
fn diagnostic_entrypoint_rejects_directory_input() -> Result<(), String> {
    let root = workspace()?;
    let output = root.join("feature.json");
    let binary_sha = current_binary_sha()?;
    let expected_error = expected_read_error(&root)?;
    let child = run_child(&root, &output, &binary_sha)?;
    let context = format!("{TEST_NAME}: directory input");
    assert_child_failure(child, &context, &[&expected_error])?;
    assert!(!output.exists());
    std::fs::remove_dir_all(root).map_err(test_error)?;
    Ok(())
}

#[test]
fn diagnostic_entrypoint_rejects_directory_output() -> Result<(), String> {
    let root = workspace()?;
    let (input, output, _) = valid_fixture(&root)?;
    let binary_sha = current_binary_sha()?;
    assert_valid_control(&input, &output, &binary_sha);
    assert!(output.is_file());
    std::fs::remove_file(&output).map_err(test_error)?;
    std::fs::create_dir(&output).map_err(test_error)?;
    let expected_error = expected_write_error(&output)?;
    let child = run_child(&input, &output, &binary_sha)?;
    let context = format!("{TEST_NAME}: directory output");
    assert_child_failure(child, &context, &[&expected_error])?;
    assert!(output.is_dir());
    std::fs::remove_dir_all(root).map_err(test_error)?;
    Ok(())
}

#[test]
fn diagnostic_entrypoint_rejects_script_compile_error() -> Result<(), String> {
    let root = workspace()?;
    let input = root.join("invalid-script.html");
    let output = root.join("feature.json");
    let html = "<script>if (</script>";
    std::fs::write(&input, html).map_err(test_error)?;
    let binary_sha = current_binary_sha()?;
    let child = run_child(&input, &output, &binary_sha)?;
    let context = format!("{TEST_NAME}: script compile error");
    assert_child_failure(child, &context, &["JavaScript compile error"])?;
    assert!(!output.exists());
    std::fs::remove_dir_all(root).map_err(test_error)?;
    Ok(())
}

#[test]
fn diagnostic_entrypoint_rejects_each_missing_required_environment() -> Result<(), String> {
    let root = workspace()?;
    let (input, output, _) = valid_fixture(&root)?;
    let binary_sha = current_binary_sha()?;
    assert_valid_control(&input, &output, &binary_sha);
    assert!(output.is_file());
    std::fs::remove_file(&output).map_err(test_error)?;
    for omitted_env in [
        "KRR_HTML_FEATURE_EXPRESSION",
        "KRR_HTML_FEATURE_NONCE",
        "KRR_HTML_FEATURE_BINARY_SHA256",
        "KRR_HTML_FEATURE_OUTPUT",
    ] {
        let child = run_child_without_env(&input, &output, &binary_sha, omitted_env)?;
        let expected = if omitted_env == "KRR_HTML_FEATURE_OUTPUT" {
            "missing output"
        } else {
            "environment variable not found"
        };
        let context = format!("{TEST_NAME}: {omitted_env}");
        assert_child_failure(child, &context, &[expected])?;
        assert!(
            !output.exists(),
            "{omitted_env} must fail before report write"
        );
    }
    std::fs::remove_dir_all(root).map_err(test_error)?;
    Ok(())
}

#[test]
fn feature_node_query_and_missing_runtime_slots_fail_closed() -> Result<(), String> {
    let source = HtmlBrowserSource::new(
        "<p id=state>ready</p><script>void 0</script>",
        "https://example.test/feature.html",
    )
    .map_err(test_error)?;
    let mut session = StaticHtmlRuntime
        .start_interactive(&source)
        .map_err(test_error)?;
    assert!(session.query_feature_node("#state").is_some());
    assert!(session.query_feature_node("#missing").is_none());
    assert_eq!(
        session.observe_feature_state("document.querySelector('#state').textContent")?,
        json!("ready")
    );
    assert_missing_runtime_slots(&mut session);
    Ok(())
}

fn assert_missing_runtime_slots(session: &mut super::super::StaticHtmlRuntimeSession) {
    session.context = None;
    assert_eq!(
        session.observe_feature_state("true"),
        Err("missing runtime context".into())
    );

    let mut discarded = super::super::StaticHtmlRuntimeSession {
        context: None,
        isolate: None,
        scriptless: None,
        external_stylesheets: std::collections::HashMap::new(),
    };
    assert!(discarded.query_feature_node("#state").is_none());
    assert_eq!(
        discarded.observe_feature_state("true"),
        Err("missing runtime isolate".into())
    );
}
