use super::*;

pub(super) fn click_entry(
    session: &mut HtmlInteractiveSession,
    entry: &TocEntry,
) -> TestResult<(f32, f32, Vec<Value>)> {
    let click = session
        .hit_targets
        .iter()
        .find(|hit| hit.node_id == entry.node_id)
        .cloned()
        .ok_or_else(|| format!("missing hit target for #{}", entry.hash))?;
    let x = (click.x + click.width / 2.0).max(1.0);
    let y = (click.y + click.height / 2.0 - session.scroll_geometry.scroll_y).max(1.0);
    let mut trace = Vec::new();
    for (kind, input) in [
        ("move", HtmlBrowserInput::PointerMove { x, y }),
        ("down", HtmlBrowserInput::PointerDown { x, y, button: 0 }),
        ("up", HtmlBrowserInput::PointerUp { x, y, button: 0 }),
    ] {
        let pre = session.latest_frame().ok_or("missing pre-pointer frame")?;
        let pre_frame = json!({"generation":pre.generation,"scrollY":pre.scroll_y});
        session.dispatch_input(input).map_err(to_string)?;
        let post = session.latest_frame().ok_or("missing post-pointer frame")?;
        trace.push(json!({"kind":kind,"targetNodeId":entry.node_id,"x":x,"y":y,"preFrame":pre_frame,"postFrame":{"generation":post.generation,"scrollY":post.scroll_y}}));
    }
    Ok((x, y, trace))
}

pub(super) fn validate_catalog_toc_request(
    session: &HtmlInteractiveSession,
    entries: &[TocEntry],
    width: u32,
    height: u32,
    scale: f32,
) -> TestResult {
    let expected = ["a", "b", "c"];
    if entries.len() != expected.len()
        || entries
            .iter()
            .zip(expected)
            .any(|(entry, wanted)| entry.hash != wanted)
    {
        return Err("catalog all-TOC target inventory differs from #a, #b, #c".into());
    }
    let viewport = session.viewport;
    if viewport.width != width || viewport.height != height || viewport.device_scale_factor != scale
    {
        return Err("all-TOC capture viewport differs from the catalog condition".into());
    }
    Ok(())
}

fn prepare_catalog_toc_click(
    session: &mut HtmlInteractiveSession,
    entry: &TocEntry,
    height: u32,
) -> TestResult<CatalogTocClick> {
    let hash_before = current_location_hash(session);
    let (_, _, pointer_trace) = click_entry(session, entry)?;
    assert_fragment(session, &entry.hash)?;
    let prepared = prepare_capture(session, entry, height)?;
    Ok(CatalogTocClick {
        hash_before,
        pointer_trace,
        prepared,
    })
}

pub(super) fn capture_catalog_toc_link(
    session: &mut HtmlInteractiveSession,
    output: &Path,
    width: u32,
    height: u32,
    index: usize,
    entry: &TocEntry,
    source: &HtmlBrowserSource,
) -> TestResult<Value> {
    let click = prepare_catalog_toc_click(session, entry, height)?;
    let context = CaptureContext {
        output,
        viewport: session.viewport,
        width,
        height,
        index,
        entry,
    };
    let mut record = write_capture(&click.prepared.frame, &click.prepared.layout.svg, &context)?;
    attach_catalog_toc_evidence(
        &mut record,
        &click.prepared.frame,
        &click.pointer_trace,
        &click.hash_before,
        entry,
        source,
    );
    Ok(record)
}

fn attach_catalog_toc_evidence(
    record: &mut Value,
    frame: &HtmlBrowserFrame,
    pointer_trace: &[Value],
    hash_before: &str,
    entry: &TocEntry,
    source: &HtmlBrowserSource,
) {
    record["destination"] = json!(format!("#{}", entry.hash));
    record["hashBefore"] = json!(hash_before);
    record["hashAfter"] = json!(format!("#{}", entry.hash));
    record["scrollY"] = json!(frame.scroll_y);
    record["frame"] = json!({"generation":frame.generation,"contentHeight":frame.content_height,"scrollY":frame.scroll_y});
    record["pointerTrace"] = json!(pointer_trace);
    record["sourceSha256"] = json!(
        Sha256::digest(source.raw_html.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    );
}

fn current_location_hash(session: &HtmlInteractiveSession) -> String {
    match session.source.origin.url().fragment() {
        Some(fragment) => format!("#{fragment}"),
        None => String::new(),
    }
}
