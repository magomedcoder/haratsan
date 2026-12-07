use crate::{Llm, OpenaiCompatClient, STREAM_RESET};
use haratsan_core::config::LlmConfig;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

#[test]
fn openai_compat_client_against_local_server() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4096];
        let _ = stream.read(&mut buf);
        let body = r#"{"choices":[{"message":{"content":"pong"}}]}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(resp.as_bytes());
    });

    let mut cfg = LlmConfig::default();
    cfg.providers[0].base_url = format!("http://{addr}/v1");
    cfg.model = "demo".into();
    cfg.max_tokens = 64;
    cfg.ensure_providers();
    let client = OpenaiCompatClient::new(&cfg, None).unwrap();
    let out = client.complete("sys", "ping").unwrap();
    assert_eq!(out, "pong");
}

#[test]
fn stream_retries_after_truncated_body() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let body = "data: {\"choices\":[{\"delta\":{}}]}\r\n\r\n";
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n{body}"
            );
            let _ = stream.write_all(resp.as_bytes());
        }
        {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let body = concat!(
                "data: {\"choices\":[{\"delta\":{\"content\":\"ok\"}}]}\r\n\r\n",
                "data: [DONE]\r\n\r\n",
            );
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n{body}"
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let mut cfg = LlmConfig::default();
    cfg.providers[0].base_url = format!("http://{addr}/v1");
    cfg.model = "demo".into();
    cfg.max_tokens = 64;
    cfg.ensure_providers();
    let client = OpenaiCompatClient::new(&cfg, None).unwrap();
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen_cb = Arc::clone(&seen);
    let result = client
        .chat(
            &[crate::ChatMessage::user("hi")],
            &[],
            Some(&|d: &str| {
                seen_cb.lock().unwrap().push(d.to_string());
            }),
        )
        .unwrap();
    assert_eq!(result.content.as_deref(), Some("ok"));
    let events = seen.lock().unwrap().clone();
    assert!(
        events.iter().any(|e| e == STREAM_RESET),
        "expected STREAM_RESET before retry, got {events:?}"
    );
    assert!(events.iter().any(|e| e == "ok"));
}
