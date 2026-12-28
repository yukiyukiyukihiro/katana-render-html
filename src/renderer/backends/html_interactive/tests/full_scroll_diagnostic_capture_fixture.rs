use super::*;

pub(super) fn diagnostic_context(nonce: String) -> TestResult<Context> {
    let source_path = fixture_path()?;
    let html = fs::read_to_string(&source_path).map_err(to_string)?;
    let html_sha = sha256(html.as_bytes());
    if html_sha != HTML_SHA256 {
        return Err("fixture SHA mismatch".into());
    }
    let origin = url::Url::from_file_path(&source_path).map_err(|()| "invalid origin")?;
    let source = HtmlBrowserSource::new(html, origin.as_str()).map_err(to_string)?;
    let binary = std::env::current_exe().map_err(to_string)?;
    Ok(Context {
        source_path,
        source,
        html_sha,
        binary_sha: sha256_file(&binary)?,
        nonce,
    })
}

fn fixture_path() -> TestResult<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/html/anonymized-requirements.html")
        .canonicalize()
        .map_err(to_string)
}

pub(super) fn capture_manifest(context: &Context, output: &Path, path: &Path) -> TestResult<Value> {
    let spec = read_spec(path)?;
    if Path::new(&spec.html_path)
        .canonicalize()
        .map_err(to_string)?
        != context.source_path
    {
        return Err("manifest fixture path mismatch".into());
    }
    if sha256_file(path)? != spec.sha {
        return Err("manifest changed before capture".into());
    }
    let dir = output.join(format!("{}x{}-{}", spec.width, spec.height, context.nonce));
    fs::create_dir_all(&dir).map_err(to_string)?;
    let captures = capture_scrolls(context, &dir, &spec)?;
    if sha256_file(path)? != spec.sha {
        return Err("manifest changed after capture".into());
    }
    Ok(
        json!({"manifest": spec.path, "manifestSha256": spec.sha, "viewport": {"width": spec.width, "height": spec.height, "scale": spec.scale}, "maxScrollY": spec.max_scroll_y, "captures": captures}),
    )
}

fn capture_scrolls(context: &Context, dir: &Path, spec: &Spec) -> TestResult<Vec<Value>> {
    validate_unique_scrolls(&spec.scrolls)?;
    let viewport =
        HtmlBrowserViewport::new(spec.width, spec.height, spec.scale).map_err(to_string)?;
    let mut session =
        HtmlInteractiveSession::start(context.source.clone(), viewport).map_err(to_string)?;
    let mut captures = Vec::with_capacity(spec.scrolls.len());
    for (index, scroll) in spec.scrolls.iter().enumerate() {
        match capture_one(context, dir, spec, index, scroll, &mut session) {
            Ok(capture) => {
                captures.push(capture);
                write_partial(dir, spec, &captures, None)?;
            }
            Err(error) => {
                let message = error.to_string();
                write_partial(dir, spec, &captures, Some((index, &message)))?;
                return Err(error);
            }
        }
    }
    Ok(captures)
}

fn capture_one(
    context: &Context,
    dir: &Path,
    spec: &Spec,
    index: usize,
    scroll: &Scroll,
    session: &mut HtmlInteractiveSession,
) -> TestResult<Value> {
    let request = CaptureRequest {
        context,
        dir,
        spec,
        index,
        scroll,
    };
    let prepared = prepare_capture(&request, session)?;
    let artifacts = write_prepared_capture(&request, &prepared)?;
    let (source_after, binary_after) = verify_provenance(
        request.context,
        &prepared.source_before,
        &prepared.binary_before,
    )?;
    capture_value(&request, prepared, artifacts, source_after, binary_after)
}

fn verify_provenance(
    context: &Context,
    source_before: &str,
    binary_before: &str,
) -> TestResult<(String, String)> {
    let source_after = sha256_file(&context.source_path)?;
    let binary_after = sha256_file(&std::env::current_exe().map_err(to_string)?)?;
    if source_before != source_after || binary_before != binary_after {
        return Err("capture provenance changed".into());
    }
    Ok((source_after, binary_after))
}

fn capture_value(
    request: &CaptureRequest<'_>,
    prepared: PreparedCapture,
    artifacts: CaptureArtifacts,
    source_after: String,
    binary_after: String,
) -> TestResult<Value> {
    let frame = prepared.frame;
    let snapshot = prepared.snapshot;
    Ok(
        json!({"index": request.index, "requested": request.scroll.requested, "actual": frame.scroll_y, "generation": snapshot.generation, "contentHeight": snapshot.content_height, "viewport": {"width": request.spec.width, "height": request.spec.height, "scale": request.spec.scale}, "svgPath": artifacts.svg, "svgSha256": sha256(prepared.layout.svg.as_bytes()), "pngPath": artifacts.png, "pngSha256": sha256_file(&artifacts.png)?, "sourceSha256Before": prepared.source_before, "sourceSha256After": source_after, "binarySha256Before": prepared.binary_before, "binarySha256After": binary_after, "stateGuard": true}),
    )
}

pub(super) fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub(super) fn sha256_file(path: &Path) -> TestResult<String> {
    Ok(sha256(&fs::read(path).map_err(to_string)?))
}

#[test]
fn full_scroll_diagnostic_fixture_sha_matches_current_pin() -> TestResult {
    let fixture = fixture_path()?;
    assert_eq!(sha256_file(&fixture)?, HTML_SHA256);
    Ok(())
}
