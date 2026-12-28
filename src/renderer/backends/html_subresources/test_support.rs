use crate::renderer::backends::html_diagnostic_test_support::EventCapture;
use crate::renderer::backends::{HtmlBrowserSource, HtmlBrowserViewport};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tracing::{
    Level, Metadata,
    field::{Field, Visit},
};
use url::Url;

pub(in crate::renderer::backends::html_subresources) type TestResult<T = ()> = Result<T, String>;

#[derive(Default)]
struct WarningFields;

impl Visit for WarningFields {
    fn record_debug(&mut self, _: &Field, _: &dyn std::fmt::Debug) {}
    fn record_str(&mut self, _: &Field, _: &str) {}
}

fn warning_event(metadata: &Metadata<'_>) -> bool {
    metadata.is_event() && *metadata.level() == Level::WARN
}

pub(in crate::renderer::backends::html_subresources) fn warning_count(
    action: impl FnOnce(),
) -> usize {
    let capture = EventCapture::<WarningFields>::new(warning_event, true);
    tracing::subscriber::with_default(capture.clone(), action);
    capture.events.lock().map_or(0, |events| events.len())
}
type RequestLog = Arc<Mutex<Vec<String>>>;
pub(in crate::renderer::backends::html_subresources) type ResourceServer =
    std::thread::JoinHandle<std::io::Result<()>>;
type LocalResourceServer = (String, RequestLog, ResourceServer);

static NEXT_FIXTURE_ID: AtomicUsize = AtomicUsize::new(0);

pub(super) fn viewport() -> TestResult<HtmlBrowserViewport> {
    HtmlBrowserViewport::new(320, 240, 1.0).map_err(to_string)
}

pub(super) fn assert_frame_contains(pixels: &[u8], expected: [u8; 3]) {
    assert!(
        pixels
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[..3] == expected),
        "frame does not contain {expected:?}"
    );
}

pub(super) fn local_resource_server() -> TestResult<LocalResourceServer> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(to_string)?;
    let address = listener.local_addr().map_err(to_string)?;
    let requests = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&requests);
    let server = std::thread::spawn(move || serve_resources(listener, &recorded));
    Ok((format!("http://{address}"), requests, server))
}

pub(in crate::renderer::backends::html_subresources) fn one_response_server(
    content_type: &'static str,
    body: &'static [u8],
) -> TestResult<(String, ResourceServer)> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(to_string)?;
    let address = listener.local_addr().map_err(to_string)?;
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept()?;
        let _path = request_path(&mut stream)?;
        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(header.as_bytes())?;
        stream.write_all(body)?;
        stream.flush()?;
        stream.shutdown(Shutdown::Write)
    });
    Ok((format!("http://{address}/image.svg"), server))
}

pub(super) fn delayed_dynamic_server() -> TestResult<(String, ResourceServer)> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(to_string)?;
    let address = listener.local_addr().map_err(to_string)?;
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept()?;
        let path = request_path(&mut stream)?;
        if path != "/state.txt" {
            return Err(std::io::Error::other("unexpected dynamic request"));
        }
        std::thread::sleep(std::time::Duration::from_millis(150));
        write_response(&mut stream, b"ready")
    });
    Ok((format!("http://{address}"), server))
}

pub(in crate::renderer::backends::html_subresources) struct LocalFixture {
    pub(in crate::renderer::backends::html_subresources) root: PathBuf,
}

impl LocalFixture {
    pub(in crate::renderer::backends::html_subresources) fn new() -> TestResult<Self> {
        let root = temp_root();
        std::fs::create_dir_all(&root).map_err(to_string)?;
        std::fs::write(
            root.join("style.css"),
            "#styled { background: #10b981; width: 80px; height: 30px; }",
        )
        .map_err(to_string)?;
        std::fs::write(
            root.join("app.js"),
            "document.getElementById('scripted').style.backgroundColor = '#ef4444';",
        )
        .map_err(to_string)?;
        std::fs::write(root.join("pixel.svg"), "<svg xmlns='http://www.w3.org/2000/svg' width='8' height='8'><rect width='8' height='8' fill='#3182ce'/></svg>")
            .map_err(to_string)?;
        std::fs::write(root.join("index.html"), "<!doctype html>").map_err(to_string)?;
        Ok(Self { root })
    }

    pub(super) fn origin(&self) -> TestResult<String> {
        Url::from_file_path(self.root.join("index.html"))
            .map(|url| url.to_string())
            .map_err(file_url_error)
    }

    pub(super) fn source(&self, raw_html: &str) -> TestResult<HtmlBrowserSource> {
        HtmlBrowserSource::new(raw_html, self.origin()?).map_err(to_string)
    }

    pub(super) fn html(&self) -> &'static str {
        "<link rel=stylesheet href=style.css><div id=styled>Styled</div><div id=scripted style='width:80px;height:30px'>Scripted</div><script src=app.js></script><img src=pixel.svg style='width:40px;height:40px'>"
    }
}

fn file_url_error(_: ()) -> String {
    "fixture path is not a file URL".to_string()
}

impl Drop for LocalFixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn temp_root() -> PathBuf {
    let id = NEXT_FIXTURE_ID.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("krr-html-resources-{}-{id}", std::process::id()))
}

pub(super) fn to_string(error: impl ToString) -> String {
    error.to_string()
}

pub(super) fn must_source(fixture: &LocalFixture, raw_html: &str) -> HtmlBrowserSource {
    must_result(fixture.source(raw_html))
}

pub(super) fn must_result<T, E>(result: Result<T, E>) -> T {
    assert!(result.is_ok());
    let mut values = result.into_iter().collect::<Vec<_>>();
    values.remove(0)
}

#[cfg(test)]
#[path = "test_support_tests.rs"]
mod tests;

#[path = "test_support_request_path.rs"]
mod request_path;
#[cfg(test)]
use request_path::{missing_request_path, record_request, resource_body};
use request_path::{request_path, serve_resources, write_response};
