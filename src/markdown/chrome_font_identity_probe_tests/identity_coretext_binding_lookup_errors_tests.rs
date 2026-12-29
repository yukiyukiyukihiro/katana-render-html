use super::*;

#[test]
fn coretext_rejects_changed_physical_identity_before_lookup() -> Result<(), String> {
    let (_temp, database, selected) = physical_font_fixture()?;
    let face = database
        .faces()
        .next()
        .ok_or("fontdb did not load the real font")?;
    let mut identity = super::super::super::face_identity(&database, face)?;
    identity.file_sha256 = "0".repeat(64);
    let identity_path = identity.path.clone();
    let error = super::super::resolve_file(&identity_path, identity, &selected.post_script_name)
        .err()
        .ok_or("changed physical identity must be rejected")?;
    assert_eq!(error, IDENTITY_MISMATCH_ERROR);
    Ok(())
}

#[test]
fn coretext_rejects_a_candidate_removed_before_lookup() -> Result<(), String> {
    let (_temp, database, selected) = physical_font_fixture()?;
    let face = database.faces().next().ok_or("font face missing")?;
    let identity = super::super::super::face_identity(&database, face)?;
    let path = identity.path.clone();
    fs::remove_file(&path).map_err(|error| error.to_string())?;
    let error = super::super::resolve_file(&path, identity, &selected.post_script_name)
        .err()
        .ok_or("removed candidate must be rejected")?;
    assert!(error.starts_with("canonicalize font:"), "{error}");
    Ok(())
}

#[test]
fn coretext_rejects_descriptor_postscript_name_mismatch() -> Result<(), String> {
    let (temp, _database, _selected) = physical_font_fixture()?;
    let path = temp.path().join("physical-font.ttf");
    let descriptors = super::super::descriptors_from_url(&path)?;
    let descriptor = descriptors
        .iter()
        .next()
        .ok_or("CoreText returned no descriptor for the fixture font")?;
    let error = super::super::verify_descriptor_name(&descriptor, "krr-unmatched-postscript-name")
        .err()
        .ok_or("descriptor name mismatch must be rejected")?;
    assert_eq!(error, NAME_MISMATCH_ERROR);
    Ok(())
}

#[test]
fn coretext_lookup_rejects_paths_that_cannot_form_a_file_url() {
    for invalid in ["", "/tmp/krr-invalid\0font.ttf"] {
        let result = super::super::descriptors_from_url(Path::new(invalid));
        assert!(matches!(
            result,
            Err(error) if error == "CoreText candidate path could not be represented as a file URL"
        ));
    }
}

#[test]
fn coretext_lookup_rejects_a_missing_font_file() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    let path = temp.path().join("missing.ttf");
    let result = super::super::descriptors_from_url(&path);
    match result {
        Err(error) => assert_eq!(error, "CoreText URL descriptor lookup returned null"),
        Ok(descriptors) => assert!(descriptors.is_empty()),
    }
    Ok(())
}

#[test]
fn coretext_rejects_a_non_font_candidate_with_matching_physical_identity() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    let path = temp.path().join("not-a-font.ttf");
    fs::write(&path, b"not a font").map_err(|error| error.to_string())?;
    let (canonical, file_sha256, _) = super::super::super::physical_file(&path)?;
    let identity = PhysicalFace {
        path: canonical.clone(),
        face_index: 0,
        file_sha256,
    };
    match super::super::resolve_file(&canonical, identity, "unmatched-font") {
        Err(error) => assert_eq!(error, "CoreText URL descriptor lookup returned null"),
        Ok(matches) => assert!(matches.is_empty()),
    }
    Ok(())
}

#[test]
fn coretext_lookup_skips_descriptors_with_a_different_name() -> Result<(), String> {
    let (_temp, database, _) = physical_font_fixture()?;
    let face = database.faces().next().ok_or("font face missing")?;
    let identity = super::super::super::face_identity(&database, face)?;
    let path = identity.path.clone();
    let matches = super::super::resolve_file(&path, identity, "krr-unmatched-postscript-name")?;
    assert!(matches.is_empty());
    Ok(())
}
