use super::super::ResourceFile;
use super::super::test_support::{
    TempDirectory, physical_font_fixture, shared_physical_font_fixture,
};
use super::{
    FontResolutionCache, face_identity, physical_file, resolve_font_with_cache,
    supported_font_path, unique_file_face,
};
use resvg::usvg::fontdb::{Database, Source};
use std::fs;

const FONT_BYTES: &[u8] = katana_svg_engine::test_support::NOTO_SANS_REGULAR_FIXTURE;
const MEMORY_ONLY_ERROR: &str = "font face is memory-only, not physically attributable";
const NON_FILE_ERROR: &str = "font source is not a regular file";
const SHARED_FILE_CASES: [(&str, bool, Option<&str>); 2] = [
    ("matching bytes", false, None),
    (
        "different backing bytes",
        true,
        Some("shared font bytes differ from the physical file"),
    ),
];
const FONT_PATH_CASES: [(&str, bool); 6] = [
    ("font.ttf", true),
    ("font.OTF", true),
    ("font.ttc", true),
    ("font.otc", true),
    ("font.woff2", false),
    ("font", false),
];

#[test]
fn supported_font_path_matches_supported_extensions_case_insensitively() {
    for (path, expected) in FONT_PATH_CASES {
        assert_eq!(
            supported_font_path(std::path::Path::new(path)),
            expected,
            "{path}"
        );
    }
}

#[test]
fn physical_file_rejects_an_existing_directory() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    assert_eq!(
        physical_file(temp.path()).err().as_deref(),
        Some(NON_FILE_ERROR)
    );
    Ok(())
}

#[test]
fn physical_file_rejects_a_missing_path_before_metadata() -> Result<(), String> {
    let temp = TempDirectory::new()?;
    let missing = temp.path().join("missing-font.ttf");
    let error = physical_file(&missing)
        .err()
        .ok_or("missing physical font unexpectedly succeeded")?;
    assert!(error.starts_with("canonicalize font:"));
    Ok(())
}

#[test]
fn physical_font_face_is_bound_to_the_real_file_bytes() -> Result<(), String> {
    let (temp, database, _) = physical_font_fixture()?;
    let path = temp.path().join("physical-font.ttf");
    let face = database
        .faces()
        .next()
        .ok_or("fontdb did not load the font")?;

    let identity = face_identity(&database, face)?;
    let (canonical, digest, _) = physical_file(&path)?;
    assert_eq!(identity.path, canonical);
    assert_eq!(identity.file_sha256, digest);
    assert_eq!(identity.face_index, 0);
    Ok(())
}

#[test]
fn physical_face_handle_cannot_outlive_its_database_entry() -> Result<(), String> {
    let (_temp, mut database, _) = physical_font_fixture()?;
    let face = database
        .faces()
        .next()
        .cloned()
        .ok_or("fixture face missing")?;
    let identity = face_identity(&database, &face)?;
    database.remove_face(face.id);
    assert_eq!(physical_file(&identity.path)?.1, identity.file_sha256);
    assert_eq!(
        face_identity(&database, &face).err().as_deref(),
        Some("fontdb face bytes could not be read")
    );
    Ok(())
}

#[test]
fn custom_font_resolution_requires_the_physical_resource_in_this_capture() -> Result<(), String> {
    let (temp, resource_database, mut selected) = physical_font_fixture()?;
    selected.is_custom_font = true;
    let (body_path, bytes_sha256, _) = physical_file(&temp.path().join("physical-font.ttf"))?;
    let system_database = Database::new();
    let mut cache = FontResolutionCache::for_system_database(&system_database);
    let mut resolve = |resources: &[ResourceFile]| {
        resolve_font_with_cache(
            &system_database,
            &resource_database,
            resources,
            &selected,
            &mut cache,
        )
    };
    let captured = ResourceFile {
        url: "https://probe.invalid/captured-font".to_owned(),
        body_path: body_path.clone(),
        bytes_sha256,
    };
    assert_eq!(resolve(&[captured])?.identity.path, body_path);
    assert_eq!(
        resolve(&[]).err().as_deref(),
        Some("no exact physical face matched the CDP PostScript name")
    );
    Ok(())
}

#[test]
fn mismatched_face_source_cannot_attest_different_physical_bytes() -> Result<(), String> {
    let (temp, database, _) = physical_font_fixture()?;
    let mut face = database
        .faces()
        .next()
        .cloned()
        .ok_or("fontdb did not load the font")?;
    let other_path = temp.path().join("other-physical-font.ttf");
    let mut other_bytes = FONT_BYTES.to_vec();
    other_bytes.push(0);
    fs::write(&other_path, other_bytes).map_err(|error| error.to_string())?;
    face.source = Source::File(other_path);
    assert_eq!(
        face_identity(&database, &face).err().as_deref(),
        Some("fontdb face bytes differ from the physical file")
    );
    Ok(())
}

#[path = "identity_contract_shared_file_tests.rs"]
mod shared_file;
