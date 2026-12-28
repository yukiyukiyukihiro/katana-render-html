use super::*;

#[test]
fn loaded_custom_resource_keeps_verified_bytes_and_rejects_later_file_changes() -> Result<(), String>
{
    let (temp, _, fixture_face) = physical_font_fixture()?;
    let body_path = temp.path().join("physical-font.ttf");
    let (_, digest, _) = physical_file(&body_path)?;
    let resource = ResourceFile {
        url: "https://probe.invalid/font".to_owned(),
        body_path: body_path.clone(),
        bytes_sha256: digest.clone(),
    };
    let database = load_resource_database(&[resource])?;
    let face = database.faces().next().ok_or("captured font has no face")?;
    assert_eq!(face.post_script_name, fixture_face.post_script_name);
    assert_eq!(face_identity(&database, face)?.file_sha256, digest);

    append_changed_byte(&body_path)?;
    assert_eq!(
        database.with_face_data(face.id, |data, _| sha256(data)),
        Some(digest)
    );
    assert_eq!(
        face_identity(&database, face).err().as_deref(),
        Some("shared font bytes differ from the physical file")
    );
    Ok(())
}

#[test]
fn resource_database_rejects_invalid_path_contracts_before_loading() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    let absolute = temp.path().join("resource.ttf");
    fs::write(
        &absolute,
        katana_svg_engine::test_support::NOTO_SANS_REGULAR_FIXTURE,
    )
    .map_err(|error| error.to_string())?;
    let (_, digest, _) = physical_file(&absolute)?;
    assert_unreadable_resource_body(temp.path(), &digest);
    for (url, body_path) in [
        ("", absolute),
        (
            "https://probe.invalid/font",
            PathBuf::from("relative-font.ttf"),
        ),
    ] {
        let resource = ResourceFile {
            url: url.to_owned(),
            body_path,
            bytes_sha256: digest.clone(),
        };
        assert_eq!(
            load_resource_database(&[resource]).err().as_deref(),
            Some("resource must have a URL and absolute body path")
        );
    }
    Ok(())
}

#[test]
fn custom_resource_with_matching_sha_but_invalid_font_bytes_remains_unknown() -> Result<(), String>
{
    let (_fixture_temp, _database, mut selected) = physical_font_fixture()?;
    selected.is_custom_font = true;
    let temp = TempDirectory::new()?;
    let body = b"not a font file";
    let body_path = temp.path().join("captured-font.ttf");
    fs::write(&body_path, body).map_err(|error| error.to_string())?;
    let resource = ResourceFile {
        url: "https://probe.invalid/captured-font".to_string(),
        body_path,
        bytes_sha256: sha256(body),
    };

    let capture = probe_single_capture("invalid-custom-font-bytes", selected, vec![resource])?;
    assert_eq!(capture.status, "unknown");
    assert!(capture.font_provenance.is_empty());
    assert!(capture.unknown_reasons.iter().any(|reason| {
        reason.contains("no exact physical face matched the CDP PostScript name")
    }));
    Ok(())
}

fn assert_unreadable_resource_body(root: &Path, digest: &str) {
    for (body_path, reason) in [
        (root.join("missing.ttf"), "canonicalize font:"),
        (root.to_path_buf(), "font source is not a regular file"),
    ] {
        let resource = ResourceFile {
            url: "https://probe.invalid/font".to_string(),
            body_path,
            bytes_sha256: digest.to_owned(),
        };
        assert!(load_resource_database(&[resource]).is_err_and(|error| error.starts_with(reason)));
    }
}

#[test]
fn identity_cases_reject_missing_font_inputs() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    let missing = temp.path().join("missing-font.ttf");
    assert!(duplicate_face_resources(&missing).is_err());
    assert!(append_changed_byte(&missing).is_err());
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn changed_font_write_reports_real_file_size_limit() -> Result<(), Box<dyn std::error::Error>> {
    use crate::system::file_size_limit_test_support::FileSizeLimitTest;

    FileSizeLimitTest::run_in_child(
        module_path!(),
        "changed_font_write_reports_real_file_size_limit",
        || {
            let (temp, _, _) = physical_font_fixture()?;
            let path = temp.path().join("physical-font.ttf");
            assert!(fs::metadata(&path)?.len() > 0);
            let result = FileSizeLimitTest::with_zero_limit(|| append_changed_byte(&path))?;
            let error = result.err().ok_or("font write unexpectedly succeeded")?;
            assert!(
                error.contains(&FileSizeLimitTest::limit_error().to_string()),
                "{error}"
            );
            Ok(())
        },
    )
}
