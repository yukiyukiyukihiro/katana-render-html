use super::*;
use crate::renderer::backends::{
    HtmlArtifactProvenance, HtmlBrowserFrame, HtmlBrowserOrigin, HtmlBrowserPixelFormat,
    HtmlBrowserSource, HtmlBrowserViewport, HtmlRuntime,
};
use std::path::PathBuf;

const FINGERPRINT_HEX_LEN: usize = 64;
#[cfg(unix)]
const DENIED_FILE_MODE: u32 = 0o000;
const PARENT_TOC_VIEWPORT_WIDTH: u32 = 320;
const PARENT_TOC_VIEWPORT_HEIGHT: u32 = 180;
const PARENT_TOC_SCROLL_DELTA_Y: f32 = 120.0;
type ParentTocArtifact = (HtmlBrowserSource, HtmlBrowserViewport, HtmlFrameArtifact);

#[test]
fn real_store_roundtrip_missing_and_corrupt_paths() -> Result<(), Box<dyn std::error::Error>> {
    let (root, _owner) = test_root()?;
    let artifact = test_artifact()?;
    let store = HtmlArtifactStore::new(&root, MAX_ARTIFACT_BYTES, true)?;
    assert!(store.load("missing", &artifact.provenance)?.is_none());
    store.save("frame", &artifact)?;
    assert_eq!(
        store.load("frame", &artifact.provenance)?,
        Some(artifact.clone())
    );
    #[cfg(unix)]
    assert_load_permission_denied(&root, &store, &artifact)?;
    std::fs::write(root.join("frame.krr-frame.json"), b"not-json")?;
    assert!(matches!(
        store.load("frame", &artifact.provenance),
        Err(HtmlArtifactError::Corrupt)
    ));
    Ok(())
}

#[cfg(unix)]
#[test]
fn store_rejects_root_symlink_before_creating_target() -> Result<(), Box<dyn std::error::Error>> {
    let (parent, _owner) = test_root()?;
    let target = parent.join("target");
    let alias = parent.join("alias");
    std::os::unix::fs::symlink(&target, &alias)?;

    assert!(matches!(
        HtmlArtifactStore::new(&alias, MAX_ARTIFACT_BYTES, true),
        Err(HtmlArtifactError::SymlinkPath)
    ));
    assert!(!target.exists());

    Ok(())
}

#[test]
fn nested_regular_files_count_toward_quota_and_preserve_old_artifact()
-> Result<(), Box<dyn std::error::Error>> {
    let (root, _owner) = test_root()?;
    let artifact = test_artifact()?;
    let bytes = serde_json::to_vec(&artifact)?;
    let store = HtmlArtifactStore::new(&root, bytes.len() as u64, true)?;
    store.save("frame", &artifact)?;
    let nested = root.join("nested");
    std::fs::create_dir(&nested)?;
    std::fs::write(nested.join("unknown.bin"), vec![0; 1])?;

    assert!(matches!(
        store.save("frame", &artifact),
        Err(HtmlArtifactError::CapacityExceeded)
    ));
    assert_eq!(store.load("frame", &artifact.provenance)?, Some(artifact));

    Ok(())
}

#[test]
fn stale_runtime_artifact_is_a_miss_and_stale_expected_is_rejected()
-> Result<(), Box<dyn std::error::Error>> {
    let (root, _owner) = test_root()?;
    let artifact = test_artifact()?;
    let store = HtmlArtifactStore::new(&root, MAX_ARTIFACT_BYTES, true)?;
    let mut stale = artifact.clone();
    stale.provenance.runtime_version = "0.0.0".into();
    std::fs::write(
        root.join("stale.krr-frame.json"),
        serde_json::to_vec(&stale)?,
    )?;

    assert!(store.load("stale", &artifact.provenance)?.is_none());
    assert!(matches!(
        store.load("stale", &stale.provenance),
        Err(HtmlArtifactError::InvalidProvenance(_))
    ));
    assert!(matches!(
        store.save("stale", &stale),
        Err(HtmlArtifactError::InvalidProvenance(_))
    ));

    Ok(())
}

#[test]
fn root_replacement_is_rejected_before_artifact_io() -> Result<(), Box<dyn std::error::Error>> {
    let (root, _owner) = test_root()?;
    let artifact = test_artifact()?;
    let store = HtmlArtifactStore::new(&root, MAX_ARTIFACT_BYTES, true)?;
    std::fs::remove_dir(&root)?;
    assert!(store.load("frame", &artifact.provenance)?.is_none());
    std::fs::write(&root, b"root replacement")?;

    assert!(matches!(
        store.save("frame", &artifact),
        Err(HtmlArtifactError::Io(_))
    ));
    assert!(matches!(
        store.load("frame", &artifact.provenance),
        Err(HtmlArtifactError::Io(_))
    ));

    Ok(())
}

fn test_root() -> std::io::Result<(PathBuf, tempfile::TempDir)> {
    let parent = std::fs::canonicalize(std::env::temp_dir())?;
    let owner = tempfile::Builder::new()
        .prefix("krr-store-real-")
        .tempdir_in(parent)?;
    let root = owner.path().join("store");
    std::fs::create_dir(&root)?;
    Ok((root, owner))
}

fn test_artifact() -> Result<HtmlFrameArtifact, Box<dyn std::error::Error>> {
    let origin = HtmlBrowserOrigin::parse("https://example.test/frame.html")?;
    let viewport = HtmlBrowserViewport::new(1, 1, 1.0)?;
    let provenance = HtmlArtifactProvenance {
        source_sha256: "a".repeat(FINGERPRINT_HEX_LEN),
        origin: origin.clone(),
        runtime_version: env!("CARGO_PKG_VERSION").to_owned(),
        viewport,
        render_config_fingerprint: "b".repeat(FINGERPRINT_HEX_LEN),
        resource_content_fingerprint: "c".repeat(FINGERPRINT_HEX_LEN),
        font_content_fingerprint: "d".repeat(FINGERPRINT_HEX_LEN),
    };
    let frame = HtmlBrowserFrame::new(
        1,
        origin,
        viewport,
        HtmlBrowserPixelFormat::Rgba8,
        vec![0; 4],
    )?;
    Ok(HtmlFrameArtifact::new(provenance, frame)?)
}

#[test]
fn parent_toc_store_roundtrip_rejects_source_and_artifact_tampering()
-> Result<(), Box<dyn std::error::Error>> {
    let (root, _owner) = test_root()?;
    let (source, viewport, artifact) = parent_toc_artifact()?;
    let store = HtmlArtifactStore::new(&root, MAX_ARTIFACT_BYTES, true)?;
    store.save("parent-toc", &artifact)?;
    let loaded = store
        .load("parent-toc", &artifact.provenance)?
        .ok_or("parent TOC artifact missing after save")?;
    assert_parent_toc_resume(&loaded, &source, viewport)?;
    assert_tampered_artifact_is_rejected(&root, &store, &artifact.provenance)?;
    assert_nonregular_store_entry_is_rejected(&root, &store, &artifact.provenance)?;
    #[cfg(unix)]
    assert_symlink_loop_is_rejected(&root, &store, &artifact)?;
    Ok(())
}

#[path = "store_real_artifact_integrity_tests.rs"]
mod artifact_integrity_tests;
use artifact_integrity_tests::*;
