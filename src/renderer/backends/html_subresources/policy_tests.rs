use super::HtmlSubresourcePolicy;
use crate::renderer::backends::HtmlBrowserSource;
use url::Url;

#[test]
fn unsupported_scheme_is_not_an_allowed_subresource() -> Result<(), Box<dyn std::error::Error>> {
    let source = HtmlBrowserSource::new("<p>ok</p>", "https://example.test/index.html")?;
    let unsupported = Url::parse("ftp://example.test/image.png")?;
    let policy = HtmlSubresourcePolicy::from_source(&source);

    assert!(!policy.allows_subresource("ftp://example.test/image.png", &unsupported));
    Ok(())
}

#[test]
fn remote_file_url_is_not_a_local_iframe_path() -> Result<(), Box<dyn std::error::Error>> {
    let remote = Url::parse("file://example.test/frame.html")?;
    let non_file = Url::parse("data:text/plain,frame")?;

    assert!(HtmlSubresourcePolicy::local_file_path(&remote, "frame.html").is_err());
    assert!(HtmlSubresourcePolicy::local_file_path(&non_file, "frame.html").is_err());
    Ok(())
}

#[test]
fn dynamic_requests_are_limited_to_the_document_origin() -> Result<(), Box<dyn std::error::Error>> {
    let source = HtmlBrowserSource::new("<p>ok</p>", "https://example.test/app/index.html")?;
    let policy = HtmlSubresourcePolicy::from_source(&source);

    assert_eq!(
        policy
            .resolve_same_origin_request("../state.json")?
            .as_str(),
        "https://example.test/state.json"
    );
    assert!(
        policy
            .resolve_same_origin_request("https://other.test/state.json")
            .is_err()
    );
    assert!(
        policy
            .resolve_same_origin_request("http://example.test/state.json")
            .is_err()
    );
    Ok(())
}
