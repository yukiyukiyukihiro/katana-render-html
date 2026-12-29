use super::*;

pub(super) fn read_request() -> Result<(Request, String, String, String), String> {
    let request = load_request()?;
    let (html, source_sha, origin) = read_input(&request)?;
    if request.output.is_relative() {
        return Err("output directory must be absolute".to_owned());
    }
    std::fs::create_dir(&request.output)
        .map_err(|error| format!("create fresh output: {error}"))?;
    Ok((request, html, source_sha, origin))
}

fn load_request() -> Result<Request, String> {
    let request_path = std::env::var_os("KRR_HTML_FONT_AUDIT_REQUEST")
        .map(PathBuf::from)
        .ok_or("KRR_HTML_FONT_AUDIT_REQUEST is required")?;
    if request_path.is_relative() {
        return Err("KRR_HTML_FONT_AUDIT_REQUEST must be absolute".to_owned());
    }
    serde_json::from_slice(
        &std::fs::read(&request_path).map_err(|error| format!("read request: {error}"))?,
    )
    .map_err(|error| format!("parse request: {error}"))
}

fn read_input(request: &Request) -> Result<(String, String, String), String> {
    let input = request
        .input
        .canonicalize()
        .map_err(|error| format!("canonicalize input: {error}"))?;
    let html = std::fs::read_to_string(&input).map_err(|error| format!("read input: {error}"))?;
    let source_sha = ProbeIo::sha256(html.as_bytes());
    if source_sha != request.expected_source_sha256 {
        return Err("input source SHA256 does not match request".to_owned());
    }
    let origin = url::Url::from_file_path(&input)
        .map_err(|()| "input path cannot form file origin".to_owned())?
        .to_string();
    Ok((html, source_sha, origin))
}
