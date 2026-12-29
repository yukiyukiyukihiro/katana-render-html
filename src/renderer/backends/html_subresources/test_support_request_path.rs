const REQUEST_COUNT: usize = 3;
const BUFFER_SIZE: usize = 1024;

use super::*;

pub(super) fn serve_resources(
    listener: TcpListener,
    requests: &Mutex<Vec<String>>,
) -> std::io::Result<()> {
    for _ in 0..REQUEST_COUNT {
        let (mut stream, _) = listener.accept()?;
        let path = request_path(&mut stream)?;
        record_request(requests, path.clone())?;
        let body = resource_body(&path)?;
        write_response(&mut stream, body.as_bytes())?;
    }
    Ok(())
}

pub(super) fn record_request(requests: &Mutex<Vec<String>>, path: String) -> std::io::Result<()> {
    requests
        .lock()
        .map_err(|_| std::io::Error::other("request log lock was poisoned"))?
        .push(path);
    Ok(())
}

pub(super) fn resource_body(path: &str) -> std::io::Result<&'static str> {
    match path {
        "/style.css" => Ok("#styled { background: #10b981; width: 80px; height: 30px; }"),
        "/app.js" => Ok("document.getElementById('scripted').style.backgroundColor = '#ef4444';"),
        "/pixel.svg" => Ok(
            "<svg xmlns='http://www.w3.org/2000/svg' width='8' height='8'><rect width='8' height='8' fill='#3182ce'/></svg>",
        ),
        _ => Err(std::io::Error::other("unexpected subresource request")),
    }
}

pub(super) fn request_path(stream: &mut std::net::TcpStream) -> std::io::Result<String> {
    let mut request = [0_u8; BUFFER_SIZE];
    let length = stream.read(&mut request)?;
    let request = std::str::from_utf8(&request[..length]).map_err(std::io::Error::other)?;
    request
        .split_ascii_whitespace()
        .nth(1)
        .map(str::to_string)
        .ok_or_else(missing_request_path)
}

pub(super) fn missing_request_path() -> std::io::Error {
    std::io::Error::other("request path is missing")
}

pub(super) fn write_response(stream: &mut std::net::TcpStream, body: &[u8]) -> std::io::Result<()> {
    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()?;
    stream.shutdown(Shutdown::Write)
}
