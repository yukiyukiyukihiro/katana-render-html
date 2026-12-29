use super::*;

#[test]
fn cross_origin_network_iframe_sources_are_not_fetched() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(to_string)?;
    let address = listener.local_addr().map_err(to_string)?;
    listener.set_nonblocking(true).map_err(to_string)?;
    let source = HtmlBrowserSource::new(
        format!("<iframe src=http://{address}/frame.html></iframe><p>Visible</p>"),
        "https://example.test/site/index.html",
    )
    .map_err(to_string)?;

    let _session = HtmlRuntime.open(source, viewport()?).map_err(to_string)?;
    let error = match listener.accept() {
        Err(error) => error,
        Ok(_) => return Err("iframe must not be fetched".to_string()),
    };

    assert_eq!(error.kind(), std::io::ErrorKind::WouldBlock);
    Ok(())
}

#[test]
fn missing_local_iframe_renders_an_actionable_in_frame_diagnostic() -> TestResult {
    let fixture = LocalFixture::new()?;
    let source = fixture.source(
        "<iframe style='width:300px;height:180px' src='missing&amp;frame.html'></iframe>",
    )?;
    let mut document = HtmlDocument::parse(&source.raw_html);
    HtmlSubresourceLoader::new(&source).load(&mut document);
    let rendered = document.render();

    assert!(rendered.contains("data-krr-frame-error"));
    assert!(rendered.contains("HTML iframe could not be loaded."));
    assert!(rendered.contains("missing&amp;frame.html"));

    let session = HtmlRuntime.open(source, viewport()?).map_err(to_string)?;
    let frame = session.latest_frame().ok_or("frame is missing")?;
    assert_frame_contains(&frame.pixels, [220, 38, 38]);
    Ok(())
}

#[test]
fn source_less_iframe_keeps_fallback_content_without_a_diagnostic() -> TestResult {
    let fixture = LocalFixture::new()?;
    let source = fixture.source("<iframe><strong>Fallback content</strong></iframe>")?;
    let mut document = HtmlDocument::parse(&source.raw_html);
    HtmlSubresourceLoader::new(&source).load(&mut document);
    let rendered = document.render();

    assert!(rendered.contains("Fallback content"));
    assert!(!rendered.contains("data-krr-frame-error"));
    Ok(())
}

#[test]
fn nested_directory_iframe_is_rejected_with_an_in_frame_diagnostic() -> TestResult {
    let fixture = LocalFixture::new()?;
    let nested = fixture.root.join("nested");
    std::fs::create_dir(&nested).map_err(to_string)?;
    std::fs::write(nested.join("frame.html"), "<p>Nested</p>").map_err(to_string)?;
    let source = fixture.source("<iframe src=nested/frame.html></iframe>")?;
    let mut document = HtmlDocument::parse(&source.raw_html);
    HtmlSubresourceLoader::new(&source).load(&mut document);
    let rendered = document.render();

    assert!(rendered.contains("data-krr-frame-error"));
    assert!(rendered.contains("must be in the document directory"));
    Ok(())
}

#[test]
fn local_iframe_depth_and_document_limits_render_diagnostics() -> TestResult {
    let fixture = LocalFixture::new()?;
    for depth in 0..8 {
        std::fs::write(
            fixture.root.join(format!("depth-{depth}.html")),
            format!("<iframe src=depth-{}.html></iframe>", depth + 1),
        )
        .map_err(to_string)?;
    }
    std::fs::write(fixture.root.join("shared.html"), "<p>Shared</p>").map_err(to_string)?;

    let repeated = (0..17)
        .map(|_| "<iframe src=shared.html></iframe>")
        .collect::<String>();
    let source = fixture.source(&format!("<iframe src=depth-0.html></iframe>{repeated}"))?;
    let mut document = HtmlDocument::parse(&source.raw_html);
    HtmlSubresourceLoader::new(&source).load(&mut document);
    let rendered = document.render();

    assert!(rendered.contains("iframe nesting exceeds 8"));
    assert!(rendered.contains("iframe count exceeds 16"));
    Ok(())
}
