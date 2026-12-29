use super::*;

#[test]
fn resume_rejects_corrupt_saved_frame_before_opening_runtime()
-> Result<(), Box<dyn std::error::Error>> {
    let mut saved = artifact()?;
    let expected = saved.provenance.clone();
    let viewport = expected.viewport;
    saved.frame.pixels[0] ^= 1;
    assert!(matches!(
        saved.resume_session(source()?, viewport, &expected),
        Err(HtmlArtifactError::Corrupt)
    ));
    let mut unsupported = artifact()?;
    unsupported.format_version = u16::MAX;
    assert!(matches!(
        unsupported.resume_session(source()?, viewport, &expected),
        Err(HtmlArtifactError::UnsupportedFormatVersion(u16::MAX))
    ));
    Ok(())
}

#[test]
fn contract_rejects_source_runtime_capacity_and_clear() -> Result<(), Box<dyn std::error::Error>> {
    let source = source()?;
    let viewport = HtmlBrowserViewport::new(1, 1, 1.0)?;
    let provenance = provenance(&source, viewport)?;
    let artifact = artifact()?;
    let mut changed_source = source.clone();
    changed_source.raw_html = "<p>changed</p>".into();
    assert!(matches!(
        artifact.resume_session(changed_source, viewport, &provenance),
        Err(HtmlArtifactError::ProvenanceMismatch)
    ));
    let mut old_runtime = provenance.clone();
    old_runtime.runtime_version = "0.0.0".into();
    assert!(matches!(
        artifact.resume_session(source, viewport, &old_runtime),
        Err(HtmlArtifactError::ProvenanceMismatch)
    ));
    assert_store_capacity_and_clear(&artifact)?;
    Ok(())
}

#[test]
fn resume_reports_scroll_listener_exception() -> Result<(), Box<dyn std::error::Error>> {
    let html = r#"<style>html,body{margin:0}</style><button id="allow" style="width:100px;height:40px">Allow</button><div style="height:500px"></div><script>
let allowed = false;
document.getElementById('allow').addEventListener('click', () => { allowed = true; });
window.addEventListener('scroll', () => { if (!allowed) throw new Error('resume scroll listener failed'); });
</script>"#;
    let source = HtmlBrowserSource::new(html, "https://example.test/scroll-error.html")?;
    let viewport = HtmlBrowserViewport::new(320, 160, 1.0)?;
    let provenance = provenance(&source, viewport)?;
    let mut session = HtmlRuntime.open(source.clone(), viewport)?;
    allow_and_scroll(&mut session)?;
    let frame = session.latest_frame().ok_or("frame")?.clone();
    assert!(frame.scroll_y > 0.0);
    let artifact = HtmlFrameArtifact::new(provenance.clone(), frame)?;
    session.close()?;
    assert!(matches!(
        artifact.resume_session(source, viewport, &provenance),
        Err(HtmlArtifactError::Runtime(message)) if message.contains("resume scroll listener failed")
    ));
    Ok(())
}

fn allow_and_scroll(
    session: &mut crate::HtmlBrowserSession,
) -> Result<(), Box<dyn std::error::Error>> {
    const BUTTON_POSITION: (f32, f32) = (10.0, 10.0);
    const SAVED_SCROLL_DISTANCE: f32 = 120.0;
    let (x, y) = BUTTON_POSITION;
    for input in [
        HtmlBrowserInput::PointerMove { x, y },
        HtmlBrowserInput::PointerDown { x, y, button: 0 },
        HtmlBrowserInput::PointerUp { x, y, button: 0 },
        HtmlBrowserInput::Scroll {
            delta_x: 0.0,
            delta_y: SAVED_SCROLL_DISTANCE,
        },
    ] {
        session.dispatch_input(input)?;
    }
    Ok(())
}

#[test]
fn resume_session_reports_public_runtime_compile_error() -> Result<(), Box<dyn std::error::Error>> {
    let source = HtmlBrowserSource::new(
        "<script>if (</script>",
        "https://example.test/invalid-script.html",
    )?;
    let viewport = HtmlBrowserViewport::new(1, 1, 1.0)?;
    let frame = HtmlBrowserFrame::new(
        1,
        source.origin.clone(),
        viewport,
        HtmlBrowserPixelFormat::Rgba8,
        vec![0; 4],
    )?;
    let provenance = HtmlArtifactProvenance::for_source(&source, viewport, A, B, C)?;
    let artifact = HtmlFrameArtifact::new(provenance.clone(), frame)?;

    assert!(matches!(
        artifact.resume_session(source, viewport, &provenance),
        Err(HtmlArtifactError::Runtime(message))
            if message.contains("JavaScript compile error")
    ));
    Ok(())
}

#[test]
fn store_hit_miss_corrupt_and_explicit_lock_recovery() -> Result<(), Box<dyn std::error::Error>> {
    let (_directory, root) = root("store")?;
    let store = HtmlArtifactStore::new(&root, 1_000_000, true)?;
    let artifact = artifact()?;
    let expected = artifact.provenance.clone();
    assert_stale_temp_is_preserved(&root, &store, &artifact)?;
    assert_hit_miss_and_corrupt(&root, &store, &expected)?;
    #[cfg(unix)]
    assert_dangling_symlink_is_rejected(&root, &store, &expected)?;
    assert_explicit_lock_recovery(&root, &store, &artifact)?;
    Ok(())
}
