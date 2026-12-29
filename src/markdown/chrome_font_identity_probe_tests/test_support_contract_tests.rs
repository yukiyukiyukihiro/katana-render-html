use super::super::test_support::{
    PROBE_TEST, TempDirectory, physical_font_fixture, probe_command, read_response, run_probe_child,
};
use super::super::{
    CaptureRequest, CaptureResult, ProbeRequest, ProbeResponse, REQUEST_SCHEMA, RESPONSE_SCHEMA,
    ResourceFile, identity::physical_file, probe::probe,
};
use super::{request_sha256, verified_single_capture};
use std::fs;

const CONDITION_ID: &str = "identity-contract-case";
const INVALID_CAPTURE_RESPONSE_CASE_COUNT: usize = 5;
const RESPONSE_BINDING_ERROR: &str = "font probe response schema or request binding differs";
const CAPTURE_COUNT_ERROR: &str = "font probe response must contain one capture";
const CONDITION_ERROR: &str = "font probe response condition differs";

fn request() -> ProbeRequest {
    ProbeRequest {
        schema: REQUEST_SCHEMA.to_string(),
        captures: vec![CaptureRequest {
            condition_id: CONDITION_ID.to_string(),
            selected_fonts: Vec::new(),
            resource_files: Vec::new(),
            observer_faces: Vec::new(),
        }],
    }
}

#[test]
fn font_probe_child_rejects_relative_response_paths() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    let request_path = temp.path().join("request.json");
    let output_path = "relative-response.json";
    let bytes = serde_json::to_vec(&request()).map_err(|error| error.to_string())?;
    fs::write(&request_path, bytes).map_err(|error| error.to_string())?;
    let result = probe_command(PROBE_TEST)?
        .current_dir(temp.path())
        .env("KRR_CHROME_FONT_IDENTITY_REQUEST", request_path)
        .env("KRR_CHROME_FONT_IDENTITY_OUTPUT", output_path)
        .output()
        .map_err(|error| error.to_string())?;
    assert!(!result.status.success());
    let report = String::from_utf8_lossy(&result.stderr);
    assert!(
        report.contains("response path must be absolute"),
        "{report}"
    );
    assert!(!temp.path().join(output_path).exists());
    Ok(())
}

#[test]
fn font_probe_rejects_invalid_request_shape_and_duplicate_selected_font() -> Result<(), String> {
    let mut wrong_schema = request();
    wrong_schema.schema = "unknown-schema".into();
    let mut empty = request();
    empty.captures.clear();
    for invalid in [wrong_schema, empty] {
        assert_eq!(
            probe_serialized(&invalid).err().as_deref(),
            Some("unsupported request schema or empty capture list")
        );
    }
    let (_temp, _, selected) = physical_font_fixture()?;
    let mut duplicate = request();
    duplicate.captures[0].selected_fonts = vec![selected.clone(), selected.clone()];
    assert_eq!(
        probe_serialized(&duplicate).err().as_deref(),
        Some("duplicate CDP selected-font entry")
    );
    Ok(())
}

#[test]
fn font_probe_keeps_duplicate_resources_and_incomplete_identity_unknown() -> Result<(), String> {
    let (temp, _, mut selected) = physical_font_fixture()?;
    let resource = captured_font_resource(&temp)?;
    let mut request = request();
    selected.is_custom_font = true;
    request.captures[0].selected_fonts = vec![selected.clone()];
    request.captures[0].resource_files = vec![
        resource.clone(),
        ResourceFile {
            url: "https://example.test/same-font".into(),
            ..resource
        },
    ];
    selected.glyph_count = 0;
    request.captures.push(CaptureRequest {
        condition_id: "incomplete-font".into(),
        selected_fonts: vec![selected],
        resource_files: Vec::new(),
        observer_faces: Vec::new(),
    });
    let observed = probe_serialized(&request)?;
    assert_unknown_captures(observed)
}

#[test]
fn captured_font_bytes_do_not_resolve_a_different_postscript_name() -> Result<(), String> {
    let (temp, _, mut selected) = physical_font_fixture()?;
    let resource = captured_font_resource(&temp)?;
    selected.is_custom_font = true;
    let mut request = request();
    request.captures[0].selected_fonts = vec![selected.clone()];
    request.captures[0].resource_files = vec![resource.clone()];
    selected.post_script_name = "KRR-Uncaptured-PostScript-Face".into();
    request.captures.push(CaptureRequest {
        condition_id: "uncaptured-font".into(),
        selected_fonts: vec![selected],
        resource_files: vec![resource],
        observer_faces: Vec::new(),
    });
    let observed = probe_serialized(&request)?;
    let [verified, unknown] = observed.captures.as_slice() else {
        return Err("expected two font captures".into());
    };
    assert_eq!(verified.status, "resolved");
    assert_eq!(verified.font_provenance.len(), 1);
    assert_eq!(unknown.status, "unknown");
    assert!(unknown.font_provenance.is_empty());
    assert!(unknown.unknown_reasons.iter().any(|reason| {
        reason.contains("no exact physical face matched the CDP PostScript name")
    }));
    Ok(())
}

fn captured_font_resource(temp: &TempDirectory) -> Result<ResourceFile, String> {
    let body_path = temp.path().join("physical-font.ttf");
    let (_, bytes_sha256, _) = physical_file(&body_path)?;
    Ok(ResourceFile {
        url: "https://example.test/font".into(),
        body_path,
        bytes_sha256,
    })
}

fn probe_serialized(request: &ProbeRequest) -> Result<ProbeResponse, String> {
    let bytes = serde_json::to_vec(request).map_err(|error| error.to_string())?;
    probe(&bytes)
}

fn assert_unknown_captures(observed: ProbeResponse) -> Result<(), String> {
    let [duplicate, incomplete] = observed.captures.as_slice() else {
        return Err("expected two font captures".into());
    };
    for (capture, expected) in [
        (duplicate, "duplicate physical font resource path"),
        (incomplete, "CDP selected-font identity is incomplete"),
    ] {
        assert_eq!(capture.status, "unknown");
        assert!(capture.font_provenance.is_empty());
        assert!(
            capture
                .unknown_reasons
                .iter()
                .any(|reason| reason.contains(expected))
        );
    }
    Ok(())
}
#[path = "test_support_contract_response_tests.rs"]
mod response;
