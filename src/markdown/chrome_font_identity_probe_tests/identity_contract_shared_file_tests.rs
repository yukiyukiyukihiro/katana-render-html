use super::*;

#[test]
fn shared_file_identity_requires_matching_physical_bytes() -> Result<(), String> {
    for (case, append_byte, expected_error) in SHARED_FILE_CASES {
        let (temp, database, source_bytes) = shared_physical_font_fixture(append_byte)?;
        assert_shared_file_identity_case(&temp, &database, &source_bytes, case, expected_error)?;
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn physical_file_identity_canonicalizes_a_symlink_to_the_captured_font() -> Result<(), String> {
    let (_temp, target, alias) = linked_font_fixture()?;
    let mut database = Database::new();
    database
        .load_font_file(&alias)
        .map_err(|error| error.to_string())?;
    let face = database.faces().next().ok_or("fixture face missing")?;

    let identity = face_identity(&database, face)?;
    assert_eq!(
        identity.path,
        fs::canonicalize(&target).map_err(|error| error.to_string())?
    );
    assert_eq!(identity.file_sha256, super::super::sha256(FONT_BYTES));
    Ok(())
}

#[cfg(unix)]
#[test]
fn resource_database_rejects_symlink_aliases_of_one_physical_font() -> Result<(), String> {
    let (_temp, target, alias) = linked_font_fixture()?;
    let digest = super::super::sha256(FONT_BYTES);
    let resources = [target, alias].map(|body_path| ResourceFile {
        url: "https://probe.invalid/font".to_owned(),
        body_path,
        bytes_sha256: digest.clone(),
    });

    assert_eq!(
        super::super::load_resource_database(&resources)
            .err()
            .as_deref(),
        Some("duplicate physical font resource path")
    );
    Ok(())
}

#[cfg(unix)]
fn linked_font_fixture() -> Result<(TempDirectory, std::path::PathBuf, std::path::PathBuf), String>
{
    let (temp, _, _) = physical_font_fixture()?;
    let target = temp.path().join("physical-font.ttf");
    let alias = temp.path().join("font-alias.ttf");
    std::os::unix::fs::symlink(&target, &alias).map_err(|error| error.to_string())?;
    Ok((temp, target, alias))
}

#[test]
fn unique_shared_font_is_rejected_after_its_file_is_removed() -> Result<(), String> {
    let (temp, database, _) = shared_physical_font_fixture(false)?;
    let path = temp.path().join("physical-font.ttf");
    assert!(unique_file_face(&database).is_some());
    fs::remove_file(&path).map_err(|error| error.to_string())?;
    assert!(unique_file_face(&database).is_none());
    Ok(())
}

fn assert_shared_file_identity_case(
    temp: &TempDirectory,
    database: &Database,
    source_bytes: &[u8],
    case: &str,
    expected_error: Option<&str>,
) -> Result<(), String> {
    let path = temp.path().join("physical-font.ttf");
    let face = database
        .faces()
        .next()
        .ok_or("SharedFile face is missing")?;
    let Source::SharedFile(source_path, backing_bytes) = &face.source else {
        return Err("fontdb did not retain the SharedFile source".to_string());
    };
    assert_eq!(source_path, &path, "{case}");
    assert_eq!(backing_bytes.as_ref().as_ref(), source_bytes, "{case}");

    let result = face_identity(database, face);
    if let Some(expected_error) = expected_error {
        assert_eq!(result.err().as_deref(), Some(expected_error), "{case}");
    } else {
        let identity = result?;
        let (canonical, digest, _) = physical_file(&path)?;
        assert_eq!(identity.path, canonical, "{case}");
        assert_eq!(identity.file_sha256, digest, "{case}");
        assert_eq!(identity.face_index, 0, "{case}");
    }
    Ok(())
}

#[test]
fn binary_font_has_no_physical_identity_or_unique_file_face() -> Result<(), String> {
    let mut database = Database::new();
    database.load_font_data(FONT_BYTES.to_vec());
    let face = database
        .faces()
        .next()
        .ok_or("bundled font has no parsed face")?;

    assert_eq!(
        face_identity(&database, face).err().as_deref(),
        Some(MEMORY_ONLY_ERROR)
    );
    assert!(unique_file_face(&database).is_none());
    Ok(())
}

#[test]
fn repeated_postscript_name_is_not_a_unique_physical_face() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    let first_path = temp.path().join("first-copy.ttf");
    let second_path = temp.path().join("second-copy.ttf");
    fs::write(&first_path, FONT_BYTES).map_err(|error| error.to_string())?;
    fs::write(&second_path, FONT_BYTES).map_err(|error| error.to_string())?;
    let mut database = Database::new();
    database
        .load_font_file(&first_path)
        .map_err(|error| error.to_string())?;
    database
        .load_font_file(&second_path)
        .map_err(|error| error.to_string())?;

    assert_eq!(database.faces().count(), 2);
    assert!(unique_file_face(&database).is_none());
    Ok(())
}

#[test]
fn fontdb_face_with_unsupported_extension_is_not_a_unique_file_face() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    let path = temp.path().join("physical-font.bin");
    fs::write(&path, FONT_BYTES).map_err(|error| error.to_string())?;
    let mut database = Database::new();
    database
        .load_font_file(&path)
        .map_err(|error| error.to_string())?;

    assert_eq!(database.faces().count(), 1);
    assert!(unique_file_face(&database).is_none());
    Ok(())
}
