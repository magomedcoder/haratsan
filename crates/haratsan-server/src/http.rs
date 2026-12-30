use anyhow::{Result, bail};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

#[cfg(unix)]
use std::os::unix::net::UnixStream;

#[derive(Debug, Clone)]
pub enum Endpoint {
    Http {
        host: String,
        port: u16,
    },
    #[cfg(unix)]
    Unix {
        path: std::path::PathBuf,
    },
}

impl Endpoint {
    pub fn parse(url: &str) -> Result<Self> {
        let url = url.trim();
        if url.is_empty() {
            bail!("empty server url");
        }
        if let Some(path) = url.strip_prefix("unix://") {
            #[cfg(unix)]
            {
                return Ok(Self::Unix {
                    path: std::path::PathBuf::from(path),
                });
            }
            #[cfg(not(unix))]
            {
                let _ = path;
                bail!("unix sockets are unavailable on this platform");
            }
        }
        if url.starts_with('/') {
            #[cfg(unix)]
            {
                return Ok(Self::Unix {
                    path: std::path::PathBuf::from(url),
                });
            }
        }
        let rest = url
            .strip_prefix("http://")
            .or_else(|| url.strip_prefix("https://"))
            .unwrap_or(url);
        let hostport = rest.split('/').next().unwrap_or(rest);
        let (host, port) = if let Some((h, p)) = hostport.rsplit_once(':') {
            (h.to_string(), p.parse::<u16>()?)
        } else {
            (hostport.to_string(), 80)
        };
        if host.is_empty() {
            bail!("bad server url: {url}");
        }
        Ok(Self::Http { host, port })
    }

    pub fn connect(&self) -> Result<Stream> {
        match self {
            Self::Http { host, port } => {
                let addr = (host.as_str(), *port)
                    .to_socket_addrs()?
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("cannot resolve {host}:{port}"))?;
                let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(3))?;
                stream.set_nodelay(true)?;
                Ok(Stream::Tcp(stream))
            }
            #[cfg(unix)]
            Self::Unix { path } => {
                let stream = UnixStream::connect(path)?;
                Ok(Stream::Unix(stream))
            }
        }
    }
}

pub enum Stream {
    Tcp(TcpStream),
    #[cfg(unix)]
    Unix(UnixStream),
}

impl Stream {
    pub fn set_read_timeout(&self, timeout: Option<Duration>) -> Result<()> {
        match self {
            Self::Tcp(s) => s.set_read_timeout(timeout)?,
            #[cfg(unix)]
            Self::Unix(s) => s.set_read_timeout(timeout)?,
        }
        Ok(())
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Tcp(s) => s.read(buf),
            #[cfg(unix)]
            Self::Unix(s) => s.read(buf),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Tcp(s) => s.write(buf),
            #[cfg(unix)]
            Self::Unix(s) => s.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Tcp(s) => s.flush(),
            #[cfg(unix)]
            Self::Unix(s) => s.flush(),
        }
    }
}

pub struct HttpRequest {
    pub method: String,
    pub path: String,
    pub query: String,
    pub body: Vec<u8>,
}

pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

pub fn read_request(reader: &mut BufReader<Stream>) -> Result<HttpRequest> {
    let mut first = String::new();
    reader.read_line(&mut first)?;
    if first.is_empty() {
        bail!("empty request");
    }
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("/").to_string();
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target, String::new()),
    };
    let mut content_length = 0usize;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body)?;
    }
    Ok(HttpRequest {
        method,
        path,
        query,
        body,
    })
}

pub fn write_json(stream: &mut Stream, status: u16, value: &impl serde::Serialize) -> Result<()> {
    let body = serde_json::to_vec(value)?;
    write_response(
        stream,
        status,
        &[("Content-Type", "application/json")],
        &body,
    )
}

pub fn write_text(stream: &mut Stream, status: u16, text: &str) -> Result<()> {
    write_response(
        stream,
        status,
        &[("Content-Type", "text/plain; charset=utf-8")],
        text.as_bytes(),
    )
}

pub fn write_response(
    stream: &mut Stream,
    status: u16,
    headers: &[(&str, &str)],
    body: &[u8],
) -> Result<()> {
    let reason = match status {
        200 => "OK",
        202 => "Accepted",
        400 => "Bad Request",
        404 => "Not Found",
        409 => "Conflict",
        _ => "Error",
    };
    write!(stream, "HTTP/1.1 {status} {reason}\r\n")?;
    write!(stream, "Content-Length: {}\r\n", body.len())?;
    write!(stream, "Connection: close\r\n")?;
    for (k, v) in headers {
        write!(stream, "{k}: {v}\r\n")?;
    }
    write!(stream, "\r\n")?;
    stream.write_all(body)?;
    stream.flush()?;
    Ok(())
}

pub fn write_sse_headers(stream: &mut Stream) -> Result<()> {
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n"
    )?;
    stream.flush()?;
    Ok(())
}

pub fn write_sse(stream: &mut Stream, data: &str) -> Result<()> {
    write!(stream, "data: {data}\n\n")?;
    stream.flush()?;
    Ok(())
}

pub fn request(
    endpoint: &Endpoint,
    method: &str,
    path: &str,
    body: Option<&[u8]>,
) -> Result<HttpResponse> {
    let mut stream = endpoint.connect()?;
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    let payload = body.unwrap_or(&[]);
    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nHost: haratsan\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        payload.len()
    )?;
    if !payload.is_empty() {
        stream.write_all(payload)?;
    }
    stream.flush()?;
    read_response(&mut stream)
}

pub fn open_sse(endpoint: &Endpoint, path: &str) -> Result<BufReader<Stream>> {
    let mut stream = endpoint.connect()?;
    stream.set_read_timeout(None)?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: haratsan\r\nAccept: text/event-stream\r\nConnection: keep-alive\r\n\r\n"
    )?;
    stream.flush()?;
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader.read_line(&mut first)?;
    if !first.contains("200") {
        bail!("sse failed: {}", first.trim());
    }
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        if line.trim().is_empty() {
            break;
        }
    }
    Ok(reader)
}

pub fn read_sse_data(reader: &mut BufReader<Stream>) -> Result<Option<String>> {
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(data) = trimmed.strip_prefix("data:") {
            return Ok(Some(data.trim().to_string()));
        }
    }
}

fn read_response(stream: &mut Stream) -> Result<HttpResponse> {
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader.read_line(&mut first)?;
    let status = first
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let mut content_length = None;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().ok();
            }
        }
    }
    let mut body = Vec::new();
    if let Some(n) = content_length {
        body.resize(n, 0);
        if n > 0 {
            reader.read_exact(&mut body)?;
        }
    } else {
        reader.read_to_end(&mut body)?;
    }
    Ok(HttpResponse { status, body })
}

pub fn query_value(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(v.to_string());
            }
        }
    }
    None
}
