use super::*;

#[test]
fn existing_resource_body_is_rejected_without_replacement() -> Result<(), String> {
    let fixture = LocalFixture::new()?;
    let path = fixture.root.join("existing-body.bin");
    let original = b"original body";
    std::fs::write(&path, original).map_err(|error| error.to_string())?;

    let error = super::super::persist_body(&path, b"replacement")
        .err()
        .ok_or("existing resource body was accepted")?;
    assert!(error.contains("could not create fresh resource body"));
    assert_eq!(
        std::fs::read(&path)
            .map_err(|error| error.to_string())?
            .as_slice(),
        original.as_slice()
    );
    Ok(())
}

#[test]
fn file_load_persists_the_actual_bytes_and_url() -> Result<(), String> {
    let fixture = LocalFixture::new()?;
    let source = fixture.root.join("source.bin");
    let output = fixture.root.join("bodies");
    let bytes = b"actual file body\0";
    std::fs::write(&source, bytes).map_err(|error| error.to_string())?;
    let url = url::Url::from_file_path(&source).map_err(|()| "invalid fixture path")?;
    let scope = ResourceAuditScope::start();

    assert_eq!(transport::load_text(&url)?.as_bytes(), bytes);
    let inventory = scope.finish(&output)?;

    assert!(inventory.complete);
    assert_eq!(inventory.requests.as_array().map(Vec::len), Some(1));
    let row = &inventory.requests[0];
    assert_eq!(row["url"], url.as_str());
    assert_eq!(row["loaded"], true);
    let body_path = PathBuf::from(row["bodyPath"].as_str().ok_or("body path missing")?);
    assert_eq!(
        std::fs::read(body_path).map_err(|error| error.to_string())?,
        bytes
    );
    assert_eq!(
        row["bytesSha256"],
        "16cbaea3379939638f3865c2098a1c0ad95631e1b774c4e9667dd9f2f91e0c3a"
    );
    Ok(())
}

#[test]
fn http_image_body_is_observed_from_the_actual_response() -> Result<(), String> {
    let fixture = LocalFixture::new()?;
    let output = fixture.root.join("bodies");
    let bytes = b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>";
    let (address, server) = one_response_server("image/svg+xml", bytes)?;
    let url = url::Url::parse(&address).map_err(|error| error.to_string())?;
    let scope = ResourceAuditScope::start();

    let loaded = super::super::super::transport::load_image_data_url(&url)?;
    assert!(loaded.starts_with("data:image/svg+xml;base64,"));
    let inventory = scope.finish(&output)?;

    server
        .join()
        .map_err(|_| "HTTP fixture server panicked")?
        .map_err(|error| error.to_string())?;
    assert!(inventory.complete);
    assert_eq!(inventory.requests.as_array().map(Vec::len), Some(1));
    let row = &inventory.requests[0];
    assert_eq!(row["url"], url.as_str());
    let body_path = PathBuf::from(row["bodyPath"].as_str().ok_or("body path missing")?);
    assert_eq!(
        std::fs::read(body_path).map_err(|error| error.to_string())?,
        bytes
    );
    assert_eq!(row["bytesSha256"], super::super::sha256(bytes));
    Ok(())
}

#[test]
fn relative_body_directory_is_rejected_before_writing() -> Result<(), String> {
    let scope = ResourceAuditScope::start();
    let result = scope.finish(std::path::Path::new("relative-resource-audit-bodies"));
    assert_eq!(
        result.err().as_deref(),
        Some("resource body directory must be an absolute path")
    );
    Ok(())
}
