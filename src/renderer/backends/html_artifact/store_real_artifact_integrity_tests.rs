use super::*;

pub(super) fn parent_toc_artifact() -> Result<ParentTocArtifact, Box<dyn std::error::Error>> {
    let source = HtmlBrowserSource::new(
        "<!doctype html><style>body{margin:0}nav{position:fixed;top:0;left:0}main{margin-top:32px;min-height:900px}</style><nav aria-label='Contents'><a href='#reservation'>Reservations</a></nav><main id='reservation'><h1>Library reservations</h1><div style='height:800px'>Reservation details</div></main>",
        "https://example.test/parent-toc.html",
    )?;
    let viewport =
        HtmlBrowserViewport::new(PARENT_TOC_VIEWPORT_WIDTH, PARENT_TOC_VIEWPORT_HEIGHT, 1.0)?;
    let provenance = HtmlArtifactProvenance::for_source(
        &source,
        viewport,
        "a".repeat(FINGERPRINT_HEX_LEN),
        "b".repeat(FINGERPRINT_HEX_LEN),
        "c".repeat(FINGERPRINT_HEX_LEN),
    )?;
    let mut session = HtmlRuntime.open(source.clone(), viewport)?;
    session.dispatch_input(crate::renderer::backends::HtmlBrowserInput::Scroll {
        delta_x: 0.0,
        delta_y: PARENT_TOC_SCROLL_DELTA_Y,
    })?;
    let frame = session
        .latest_frame()
        .ok_or("parent TOC frame missing")?
        .clone();
    session.close()?;
    Ok((source, viewport, HtmlFrameArtifact::new(provenance, frame)?))
}

pub(super) fn assert_parent_toc_resume(
    artifact: &HtmlFrameArtifact,
    source: &HtmlBrowserSource,
    viewport: HtmlBrowserViewport,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut resumed = artifact.resume_session(source.clone(), viewport, &artifact.provenance)?;
    assert!(
        resumed
            .latest_frame()
            .is_some_and(|frame| frame.scroll_y > 0.0)
    );
    resumed.close()?;
    let changed_toc = HtmlBrowserSource::new(
        source.raw_html.replace("Reservations", "Catalog"),
        source.origin.as_str(),
    )?;
    assert!(matches!(
        artifact.resume_session(changed_toc, viewport, &artifact.provenance),
        Err(HtmlArtifactError::ProvenanceMismatch)
    ));
    Ok(())
}

pub(super) fn assert_tampered_artifact_is_rejected(
    root: &std::path::Path,
    store: &HtmlArtifactStore,
    expected: &HtmlArtifactProvenance,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = root.join("parent-toc.krr-frame.json");
    let mut value: serde_json::Value = serde_json::from_slice(&std::fs::read(&path)?)?;
    let pixel = value["frame"]["pixels"][0]
        .as_u64()
        .ok_or("stored frame pixel missing")? as u8;
    value["frame"]["pixels"][0] = serde_json::json!(pixel ^ 1);
    std::fs::write(&path, serde_json::to_vec(&value)?)?;
    assert!(matches!(
        store.load("parent-toc", expected),
        Err(HtmlArtifactError::Corrupt)
    ));
    Ok(())
}

pub(super) fn assert_nonregular_store_entry_is_rejected(
    root: &std::path::Path,
    store: &HtmlArtifactStore,
    expected: &HtmlArtifactProvenance,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = root.join("directory.krr-frame.json");
    std::fs::create_dir(&path)?;
    assert!(matches!(
        store.load("directory", expected),
        Err(HtmlArtifactError::Io(_))
    ));
    assert!(matches!(
        store.clear("directory"),
        Err(HtmlArtifactError::Io(_))
    ));
    std::fs::remove_dir(path)?;
    Ok(())
}

#[cfg(unix)]
pub(super) fn assert_load_permission_denied(
    root: &std::path::Path,
    store: &HtmlArtifactStore,
    artifact: &HtmlFrameArtifact,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::{io::ErrorKind::PermissionDenied, os::unix::fs::PermissionsExt};
    let path = root.join("frame.krr-frame.json");
    let bytes = std::fs::read(&path)?;
    let original = std::fs::metadata(&path)?.permissions();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(DENIED_FILE_MODE))?;
    let result = store.load("frame", &artifact.provenance);
    std::fs::set_permissions(&path, original)?;
    assert!(
        matches!(result, Err(HtmlArtifactError::Io(error)) if error.kind() == PermissionDenied)
    );
    assert_eq!(std::fs::read(&path)?, bytes);
    Ok(())
}

#[cfg(unix)]
pub(super) fn assert_symlink_loop_is_rejected(
    root: &std::path::Path,
    store: &HtmlArtifactStore,
    artifact: &HtmlFrameArtifact,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = root.join("loop.krr-frame.json");
    std::os::unix::fs::symlink(&path, &path)?;
    assert!(matches!(
        store.save("loop", artifact),
        Err(HtmlArtifactError::SymlinkPath)
    ));
    assert!(matches!(
        store.load("loop", &artifact.provenance),
        Err(HtmlArtifactError::SymlinkPath)
    ));
    std::fs::remove_file(path)?;
    Ok(())
}
