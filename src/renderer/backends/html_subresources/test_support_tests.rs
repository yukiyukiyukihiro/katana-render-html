use super::{
    delayed_dynamic_server, file_url_error, missing_request_path, record_request, resource_body,
    to_string,
};
use crate::renderer::backends::html_browser::HtmlBrowserError;
use std::io::Write;
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use url::Url;

#[test]
fn delayed_dynamic_server_rejects_unexpected_request_path() {
    let (origin, server) = super::must_result(delayed_dynamic_server());
    let mut stream = super::must_result(TcpStream::connect(origin.trim_start_matches("http://")));
    super::must_result(stream.write_all(
        b"GET /unexpected.txt HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    ));
    super::must_result(stream.shutdown(std::net::Shutdown::Write));
    let result = super::must_result(server.join());
    assert!(matches!(
        result,
        Err(error) if error.to_string() == "unexpected dynamic request"
    ));
}

#[test]
fn support_helpers_report_unexpected_resources_and_stringify_errors() {
    assert!(resource_body("/missing.css").is_err());
    assert_eq!(to_string("fixture failure"), "fixture failure");
    assert_eq!(to_string("owned failure".to_string()), "owned failure");
    assert_eq!(to_string(std::io::Error::other("io failure")), "io failure");
    assert_eq!(
        to_string(HtmlBrowserError::InvalidViewport),
        "browser viewport dimensions must be non-zero"
    );
}

#[test]
fn support_helpers_preserve_url_and_request_errors() {
    assert!(matches!(
        Url::parse("http://[").map_err(to_string),
        Err(message) if message == "invalid IPv6 address"
    ));
    assert_eq!(
        missing_request_path().to_string(),
        "request path is missing"
    );
    assert_eq!(file_url_error(()), "fixture path is not a file URL");
}

#[test]
fn poisoned_request_log_is_reported_as_an_io_error() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let poisoned = Arc::clone(&requests);
    let thread = std::thread::spawn(move || {
        let _result = poisoned
            .lock()
            .map(|_guard| std::panic::resume_unwind(Box::new("poison request log")));
    });
    let _ = thread.join();

    assert!(matches!(
        record_request(&requests, "/style.css".to_string()),
        Err(error) if error.to_string() == "request log lock was poisoned"
    ));
}
