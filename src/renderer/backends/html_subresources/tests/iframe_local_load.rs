use super::*;

#[test]
fn same_root_local_iframe_joins_dom_css_javascript_and_load_event() -> TestResult {
    let fixture = LocalFixture::new()?;
    let source = slide_wrapper_source(&fixture)?;
    let rendered = load_rendered(&source)?;

    assert!(!rendered.contains("Fallback must be replaced"));
    let session = HtmlRuntime.open(source, viewport()?).map_err(to_string)?;
    let frame = session.latest_frame().ok_or("frame is missing")?;
    assert_frame_contains(&frame.pixels, [53, 168, 83]);
    assert!(
        !frame.pixels.as_chunks::<4>().0.iter().any(|pixel| {
            pixel[0] == 239 && pixel[1] == 68 && pixel[2] == 68 && pixel[3] == 255
        })
    );
    Ok(())
}

fn slide_wrapper_source(fixture: &LocalFixture) -> TestResult<HtmlBrowserSource> {
    std::fs::write(fixture.root.join("source.html"), SLIDE_SOURCE).map_err(to_string)?;
    let origin = format!("{}?slide=2", fixture.origin()?);
    HtmlBrowserSource::new(SLIDE_WRAPPER, origin).map_err(to_string)
}

#[test]
fn local_iframe_escape_is_blocked_without_replacing_the_main_document() -> TestResult {
    let fixture = LocalFixture::new()?;
    let (outside, source) = escaped_iframe_source(&fixture)?;
    let rendered = load_rendered(&source)?;
    let session = HtmlRuntime.open(source, viewport()?).map_err(to_string)?;
    let frame = session.latest_frame().ok_or("frame is missing")?;
    std::fs::remove_file(outside).map_err(to_string)?;

    assert!(rendered.contains("data-krr-frame-error"));
    assert!(rendered.contains("Main"));
    assert!(!rendered.contains("Outside"));
    assert_eq!(frame.pixels.len(), 320 * 240 * 4);
    Ok(())
}

fn escaped_iframe_source(
    fixture: &LocalFixture,
) -> TestResult<(std::path::PathBuf, HtmlBrowserSource)> {
    let outside = fixture
        .root
        .parent()
        .ok_or("fixture parent is missing")?
        .join(format!("krr-outside-frame-{}.html", std::process::id()));
    std::fs::write(
        &outside,
        "<div style='width:100px;height:100px;background:#ef4444'>Outside</div>",
    )
    .map_err(to_string)?;
    let reference = format!(
        "../{}",
        outside
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("outside filename")?
    );
    let source = fixture.source(&format!(
        "<iframe src='{reference}'></iframe><main style='width:100px;height:100px;background:#35a853'>Main</main>"
    ))?;
    Ok((outside, source))
}

#[test]
fn local_iframe_cycle_is_bounded_and_duplicate_frames_remain_renderable() -> TestResult {
    let fixture = LocalFixture::new()?;
    write_cycle_fixtures(&fixture)?;
    let source = fixture.source(
        "<iframe src=cycle.html></iframe><iframe src=shared.html></iframe><iframe src=shared.html></iframe>",
    )?;
    let rendered = load_rendered(&source)?;
    let session = HtmlRuntime.open(source, viewport()?).map_err(to_string)?;
    let frame = session.latest_frame().ok_or("frame is missing")?;

    assert_eq!(rendered.matches("data-krr-local-frame").count(), 3);
    assert!(rendered.contains("data-krr-frame-error"));
    assert!(rendered.contains("Cycle"));
    assert!(rendered.contains("Shared"));
    assert_eq!(frame.pixels.len(), 320 * 240 * 4);
    Ok(())
}

#[test]
fn iframe_root_and_source_errors_are_rendered_as_diagnostics() -> TestResult {
    let empty = RcDom::default();
    assert!(matches!(
        required_html_root(&empty.document, "empty iframe"),
        Err(message) if message == "empty iframe has no html root"
    ));

    let fixture = LocalFixture::new()?;
    std::fs::write(
        fixture.root.join("oversized.html"),
        vec![b'x'; HTML_BROWSER_MAX_SOURCE_BYTES + 1],
    )
    .map_err(to_string)?;
    let source = fixture.source("<iframe src=oversized.html></iframe>")?;
    let rendered = load_rendered(&source)?;
    assert!(rendered.contains("data-krr-frame-error"));
    assert!(rendered.contains("browser source exceeds"));
    Ok(())
}

#[test]
fn invalid_iframe_reference_is_reported_without_runtime_failure() -> TestResult {
    let fixture = LocalFixture::new()?;
    let source = fixture.source("<iframe src='http://['></iframe>")?;
    let rendered = load_rendered(&source)?;

    assert!(rendered.contains("data-krr-frame-error"));
    assert!(rendered.contains("resource URL is invalid"));
    Ok(())
}

#[test]
fn iframe_load_failure_emits_a_warning_and_keeps_running() -> TestResult {
    let fixture = LocalFixture::new()?;
    let source = fixture.source("<iframe src='http://['></iframe>")?;

    let warnings = warning_count(|| {
        let rendered = load_rendered(&source).expect("invalid iframe should render a diagnostic");
        assert!(rendered.contains("data-krr-frame-error"));
    });

    assert!(warnings >= 1);
    Ok(())
}

fn load_rendered(source: &HtmlBrowserSource) -> TestResult<String> {
    let mut document = HtmlDocument::parse(&source.raw_html);
    HtmlSubresourceLoader::new(source).load(&mut document);
    Ok(document.render())
}
