use super::*;

pub(super) fn write_report(output: &Path, source: &HtmlBrowserSource, report: Value) -> TestResult {
    let source_sha = Sha256::digest(source.raw_html.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let nonce = std::env::var("KRR_HTML_TOC_DIAGNOSTIC_NONCE").map_err(to_string)?;
    let report = json!({ "htmlSha256": source_sha, "executionNonce": nonce, "viewport": report["viewport"], "entries": report["entries"] });
    fs::write(
        output.join("toc-report.json"),
        serde_json::to_vec_pretty(&report).map_err(to_string)?,
    )
    .map_err(to_string)
}

pub(super) fn capture_entries(
    source: &HtmlBrowserSource,
    output: &Path,
    viewport: HtmlBrowserViewport,
    width: u32,
    height: u32,
    entries: &[TocEntry],
) -> TestResult<Vec<Value>> {
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            capture_entry(
                source,
                CaptureContext {
                    output,
                    viewport,
                    width,
                    height,
                    index,
                    entry,
                },
            )
        })
        .collect()
}

pub(super) fn write_capture(
    frame: &HtmlBrowserFrame,
    svg: &str,
    context: &CaptureContext<'_>,
) -> TestResult<Value> {
    let capture_path = capture_path(context);
    write_png(frame, &capture_path, context)?;
    let capture_sha256 = Sha256::digest(fs::read(&capture_path).map_err(to_string)?)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let svg_path = capture_path.with_extension("svg");
    let svg_sha256 = write_svg(svg, &svg_path)?;
    Ok(capture_report(
        frame,
        context,
        capture_path,
        capture_sha256,
        svg_path,
        svg_sha256,
    ))
}

fn capture_path(context: &CaptureContext<'_>) -> PathBuf {
    context.output.join(format!(
        "toc-{}x{}-{:02}-{}.png",
        context.width, context.height, context.index, context.entry.hash
    ))
}

fn write_png(frame: &HtmlBrowserFrame, path: &Path, context: &CaptureContext<'_>) -> TestResult {
    image::save_buffer_with_format(
        path,
        &frame.pixels,
        context.width,
        context.height,
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .map_err(to_string)
}

fn write_svg(svg: &str, path: &Path) -> TestResult<String> {
    fs::write(path, svg).map_err(to_string)?;
    Ok(Sha256::digest(svg.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

fn capture_report(
    frame: &HtmlBrowserFrame,
    context: &CaptureContext<'_>,
    capture_path: PathBuf,
    capture_sha256: String,
    svg_path: PathBuf,
    svg_sha256: String,
) -> Value {
    json!({
        "destination": context.entry.hash,
        "hash": format!("#{}", context.entry.hash),
        "scrollY": frame.scroll_y,
        "capturePath": capture_path,
        "captureSha256": capture_sha256,
        "targetVisible": true,
        "svgPath": svg_path,
        "svgSha256": svg_sha256
    })
}
