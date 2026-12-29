use super::types::MAX_ARTIFACT_BYTES;
use super::{
    HtmlArtifactError, HtmlArtifactProvenance, HtmlArtifactStore, HtmlBrowserInput,
    HtmlBrowserSource, HtmlBrowserViewport, HtmlFrameArtifact, HtmlRuntime,
};
use crate::{HtmlBrowserFrame, HtmlBrowserPixelFormat};
use std::process::Command;

#[path = "tests_scroll_restore.rs"]
mod scroll_restore;
#[path = "test_support.rs"]
mod test_support;
#[cfg(unix)]
use test_support::assert_dangling_symlink_is_rejected;
use test_support::{
    artifact, assert_explicit_lock_recovery, assert_hit_miss_and_corrupt,
    assert_invalid_resume_provenance, assert_other_origin_rejected, assert_stale_temp_is_preserved,
    assert_store_capacity_and_clear, exercise_resumed_interactions, html, provenance, root,
    save_initial_and_updated, source,
};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const SAVE_TEST_WIDTH: u32 = 320;
const SAVE_TEST_HEIGHT: u32 = 160;
const SAVE_TEST_STORE_CAPACITY: u64 = 8_000_000;

#[test]
fn provenance_and_frame_mutations_are_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let source = source()?;
    let viewport = HtmlBrowserViewport::new(2, 2, 1.0)?;
    let provenance = provenance(&source, viewport)?;
    assert!(
        HtmlArtifactProvenance {
            resource_content_fingerprint: String::new(),
            ..provenance.clone()
        }
        .validate()
        .is_err()
    );
    assert_other_origin_rejected(viewport, provenance)
}

#[test]
fn frame_pixel_mutation_is_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let mut changed = artifact()?;
    changed.frame.pixels[0] = 1;
    assert!(matches!(
        changed.validate(),
        Err(HtmlArtifactError::Corrupt)
    ));
    Ok(())
}

#[test]
fn encode_store_and_resume_reject_invalid_contract_inputs() -> Result<(), Box<dyn std::error::Error>>
{
    let artifact = artifact()?;
    assert!(matches!(
        artifact.encode_with_limit(1),
        Err(HtmlArtifactError::ArtifactTooLarge)
    ));
    let (_directory, root) = root("invalid-contract")?;
    let store = HtmlArtifactStore::new(&root, MAX_ARTIFACT_BYTES, true)?;
    assert!(matches!(
        store.save("../escape", &artifact),
        Err(HtmlArtifactError::InvalidKey)
    ));
    assert!(matches!(
        store.load("../escape", &artifact.provenance),
        Err(HtmlArtifactError::InvalidKey)
    ));
    assert_invalid_resume_provenance(&artifact)?;
    Ok(())
}

#[test]
fn independent_process_resume_exercises_js_form_link_scroll()
-> Result<(), Box<dyn std::error::Error>> {
    const ENV: &str = "KRR_HTML_ARTIFACT_CHILD";
    const NAME: &str = "renderer::backends::html_artifact::tests::artifact_child";
    let status = Command::new(std::env::current_exe()?)
        .args(["--exact", NAME, "--nocapture"])
        .env(ENV, "1")
        .status()?;
    assert!(status.success());
    Ok(())
}

#[test]
fn artifact_child() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var_os("KRR_HTML_ARTIFACT_CHILD").is_none() {
        return Ok(());
    }
    let (_directory, root) = root("child")?;
    let store = HtmlArtifactStore::new(&root, 8_000_000, true)?;
    let source = HtmlBrowserSource::new(html(), "https://example.test/child.html")?;
    let viewport = HtmlBrowserViewport::new(320, 160, 1.0)?;
    let provenance = provenance(&source, viewport)?;
    let mut session = HtmlRuntime.open(source.clone(), viewport)?;
    let initial = session.latest_frame().ok_or("frame")?.clone();
    save_initial_and_updated(&store, &provenance, &mut session, initial)?;
    let mut resumed = store
        .load("child", &provenance)?
        .ok_or("hit")?
        .resume_session(source, viewport, &provenance)?;
    exercise_resumed_interactions(&mut resumed)?;
    resumed.close()?;
    session.close()?;
    Ok(())
}

#[rstest::rstest]
#[case::invalid_provenance(true)]
#[case::disabled_store(false)]
fn saving_interactive_frame_rejects_invalid_provenance_and_disabled_store(
    #[case] enabled: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let temp = tempfile::tempdir()?;
    let source = HtmlBrowserSource::new(html(), "https://example.test/child.html")?;
    let viewport = HtmlBrowserViewport::new(SAVE_TEST_WIDTH, SAVE_TEST_HEIGHT, 1.0)?;
    let mut provenance = provenance(&source, viewport)?;
    let mut session = HtmlRuntime.open(source, viewport)?;
    let initial = session.latest_frame().ok_or("frame")?.clone();
    let root = temp.path().canonicalize()?;
    let store = HtmlArtifactStore::new(&root, SAVE_TEST_STORE_CAPACITY, enabled)?;
    if enabled {
        provenance.source_sha256 = "invalid".into();
    }
    let generation = initial.generation;
    let error = save_initial_and_updated(&store, &provenance, &mut session, initial)
        .err()
        .ok_or("unexpectedly saved the initial frame")?;
    assert!(matches!(
        (enabled, error.downcast_ref()),
        (true, Some(HtmlArtifactError::InvalidProvenance(_)))
            | (false, Some(HtmlArtifactError::Disabled))
    ));
    assert!(!temp.path().join("child.krr-frame.json").exists());
    assert_eq!(
        session.latest_frame().ok_or("frame")?.generation,
        generation
    );
    session.close().map_err(Into::into)
}

#[path = "tests_resume_runtime_tests.rs"]
mod resume_runtime;
