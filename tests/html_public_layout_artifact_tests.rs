use super::*;

#[test]
fn public_frame_artifact_round_trip_restores_scroll_and_rejects_other_source()
-> Result<(), Box<dyn std::error::Error>> {
    let source = source()?;
    let viewport = viewport()?;
    let mut session = HtmlRuntime.open(source.clone(), viewport)?;
    session.dispatch_input(HtmlBrowserInput::Scroll {
        delta_x: 0.0,
        delta_y: 10_000.0,
    })?;
    let frame = session
        .latest_frame()
        .ok_or("scrolled session must expose a frame")?
        .clone();
    assert!(frame.scroll_y > 0.0);
    let provenance = artifact_provenance(&source, viewport)?;
    let artifact = HtmlFrameArtifact::new(provenance.clone(), frame.clone())?;

    let store = artifact_store()?;
    store.save("scrolled", &artifact)?;
    let loaded = store
        .load("scrolled", &provenance)?
        .ok_or("saved public frame must be loadable")?;
    assert_eq!(loaded.frame, frame);

    assert_artifact_resume(&loaded, &source, &provenance, &frame)?;
    assert!(store.clear("scrolled")?);
    assert!(store.load("scrolled", &provenance)?.is_none());
    Ok(())
}

#[test]
fn public_frame_artifact_rejects_invalid_viewport_before_resume_open()
-> Result<(), Box<dyn std::error::Error>> {
    let source = source()?;
    let viewport = viewport()?;
    let session = HtmlRuntime.open(source.clone(), viewport)?;
    let frame = session
        .latest_frame()
        .ok_or("public session must expose an initial frame")?
        .clone();
    let provenance = artifact_provenance(&source, viewport)?;

    for invalid_viewport in [
        HtmlBrowserViewport {
            width: 0,
            ..viewport
        },
        HtmlBrowserViewport {
            device_scale_factor: 0.0,
            ..viewport
        },
    ] {
        let mut invalid = HtmlFrameArtifact::new(provenance.clone(), frame.clone())?;
        invalid.provenance.viewport = invalid_viewport;
        assert!(matches!(
            invalid.validate(),
            Err(HtmlArtifactError::InvalidProvenance(_))
        ));
        assert!(matches!(
            invalid.resume_session(source.clone(), viewport, &provenance),
            Err(HtmlArtifactError::InvalidProvenance(_))
        ));
    }
    Ok(())
}

fn assert_artifact_resume(
    loaded: &HtmlFrameArtifact,
    source: &HtmlBrowserSource,
    provenance: &HtmlArtifactProvenance,
    frame: &katana_render_runtime::HtmlBrowserFrame,
) -> Result<(), Box<dyn std::error::Error>> {
    let resumed = loaded.resume_session(source.clone(), frame.viewport, provenance)?;
    let resumed_frame = resumed
        .latest_frame()
        .ok_or("resumed session must expose a frame")?;
    assert!((resumed_frame.scroll_y - frame.scroll_y).abs() < 0.01);

    let changed_source = HtmlBrowserSource::new(
        format!("{PUBLIC_LAYOUT_HTML}<!-- changed -->"),
        source.origin.as_str(),
    )?;
    assert!(matches!(
        loaded.resume_session(changed_source, frame.viewport, provenance),
        Err(HtmlArtifactError::ProvenanceMismatch)
    ));
    Ok(())
}

fn artifact_provenance(
    source: &HtmlBrowserSource,
    viewport: HtmlBrowserViewport,
) -> Result<HtmlArtifactProvenance, Box<dyn std::error::Error>> {
    Ok(HtmlArtifactProvenance::for_source(
        source,
        viewport,
        "1111111111111111111111111111111111111111111111111111111111111111",
        "2222222222222222222222222222222222222222222222222222222222222222",
        "3333333333333333333333333333333333333333333333333333333333333333",
    )?)
}

fn artifact_store() -> Result<HtmlArtifactStore, Box<dyn std::error::Error>> {
    let unique = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("krr-public-layout-artifact-{unique}"));
    Ok(HtmlArtifactStore::new(&root, 16 * 1024 * 1024, true)?)
}
