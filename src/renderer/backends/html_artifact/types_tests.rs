use super::*;

fn provenance() -> Result<HtmlArtifactProvenance, Box<dyn std::error::Error>> {
    let origin = HtmlBrowserOrigin::parse("https://example.test/")?;
    Ok(HtmlArtifactProvenance {
        source_sha256: "a".repeat(SHA256_HEX_LENGTH),
        origin,
        runtime_version: env!("CARGO_PKG_VERSION").into(),
        viewport: HtmlBrowserViewport::new(1, 1, 1.0)?,
        render_config_fingerprint: "b".repeat(SHA256_HEX_LENGTH),
        resource_content_fingerprint: "c".repeat(SHA256_HEX_LENGTH),
        font_content_fingerprint: "d".repeat(SHA256_HEX_LENGTH),
    })
}

#[test]
fn validation_rejects_empty_runtime_and_fingerprints() -> Result<(), Box<dyn std::error::Error>> {
    assert_invalid_runtime()?;
    assert_invalid_standard_fingerprint()?;
    assert_invalid_content_fingerprints()?;
    Ok(())
}

#[test]
fn provenance_rejects_an_invalid_viewport_and_a_different_runtime()
-> Result<(), Box<dyn std::error::Error>> {
    let mut invalid = provenance()?;
    invalid.viewport.width = 0;
    assert!(
        matches!(invalid.validate(), Err(HtmlArtifactError::InvalidProvenance(message)) if message.contains("non-zero"))
    );
    let mut prior_runtime = provenance()?;
    prior_runtime.runtime_version = "0.0.0".to_owned();
    assert!(prior_runtime.validate().is_ok());
    assert!(
        matches!(prior_runtime.validate_current_runtime(), Err(HtmlArtifactError::InvalidProvenance(message)) if message.contains("does not match"))
    );
    Ok(())
}

fn assert_invalid_runtime() -> Result<(), Box<dyn std::error::Error>> {
    let mut invalid = provenance()?;
    invalid.runtime_version.clear();
    assert!(matches!(
        invalid.validate(),
        Err(HtmlArtifactError::InvalidProvenance(_))
    ));
    Ok(())
}

fn assert_invalid_standard_fingerprint() -> Result<(), Box<dyn std::error::Error>> {
    let mut invalid = provenance()?;
    invalid.source_sha256 = "bad".into();
    assert!(matches!(
        invalid.validate(),
        Err(HtmlArtifactError::InvalidProvenance(_))
    ));
    invalid.source_sha256 = "a".repeat(SHA256_HEX_LENGTH);
    invalid.render_config_fingerprint = "bad".into();
    assert!(matches!(
        invalid.validate(),
        Err(HtmlArtifactError::InvalidProvenance(_))
    ));
    Ok(())
}

fn assert_invalid_content_fingerprints() -> Result<(), Box<dyn std::error::Error>> {
    let mut invalid = provenance()?;
    invalid.resource_content_fingerprint = "bad".into();
    assert!(matches!(
        invalid.validate(),
        Err(HtmlArtifactError::FingerprintMissing)
    ));
    invalid.resource_content_fingerprint = "c".repeat(SHA256_HEX_LENGTH);
    invalid.font_content_fingerprint = "bad".into();
    assert!(matches!(
        invalid.validate(),
        Err(HtmlArtifactError::FingerprintMissing)
    ));
    Ok(())
}
