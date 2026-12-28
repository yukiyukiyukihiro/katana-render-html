use super::*;

pub(super) fn write_json(path: &Path, value: &Value) -> TestResult {
    fs::write(path, serde_json::to_vec_pretty(value).map_err(to_string)?).map_err(to_string)
}

pub(super) fn write_prepared_capture(
    request: &CaptureRequest<'_>,
    prepared: &PreparedCapture,
) -> TestResult<CaptureArtifacts> {
    write_capture(
        request.dir,
        request.index,
        &prepared.frame,
        &prepared.layout,
        request.spec.width,
        request.spec.height,
    )
}

fn write_capture(
    dir: &Path,
    index: usize,
    frame: &HtmlBrowserFrame,
    layout: &LayoutResult,
    width: u32,
    height: u32,
) -> TestResult<CaptureArtifacts> {
    let stem = format!("scroll-{index:03}");
    let png = dir.join(format!("{stem}.png"));
    let svg = dir.join(format!("{stem}.svg"));
    image::save_buffer_with_format(
        &png,
        &frame.pixels,
        width,
        height,
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .map_err(to_string)?;
    fs::write(&svg, &layout.svg).map_err(to_string)?;
    Ok(CaptureArtifacts { png, svg })
}

pub(super) fn write_partial(
    dir: &Path,
    spec: &Spec,
    captures: &[Value],
    failure: Option<(usize, &str)>,
) -> TestResult {
    let mut report = json!({"manifest": spec.path, "manifestSha256": spec.sha, "viewport": {"width": spec.width, "height": spec.height, "scale": spec.scale}, "maxScrollY": spec.max_scroll_y, "captures": captures, "status": if failure.is_some() { "failed" } else { "running" }});
    if let Some((index, error)) = failure {
        report["failedIndex"] = json!(index);
        report["error"] = json!(error);
    }
    write_json(&dir.join("captures.json"), &report)
}
