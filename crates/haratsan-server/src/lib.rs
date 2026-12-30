#![allow(clippy::collapsible_if)]

mod acp;
mod client;
mod daemon;
mod http;
mod paths;
mod plain;
mod proto;
mod runtime;

pub use acp::run as run_acp;
pub use client::{Client, daemon_alive, stop_daemon};
pub use daemon::stop as stop_background;
pub use daemon::{ensure as ensure_daemon, resolve_mode, run_foreground, start_background, status};
pub use http::Endpoint;
pub use plain::run_plain;
pub use proto::{DaemonInfo, PromptReq, ServerEvent, SessionView};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daemon::run_foreground;
    use crate::proto::PromptReq;
    use haratsan_core::config::with_haratsan_home;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn daemon_two_clients_see_session() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        let ws = dir.path().join("proj");
        std::fs::create_dir_all(&ws).unwrap();
        std::fs::write(ws.join("README.md"), "hi").unwrap();
        with_haratsan_home(&home, || {
            thread::spawn(|| {
                let _ = run_foreground();
            });
            for _ in 0..50 {
                if daemon_alive() {
                    break;
                }
                thread::sleep(Duration::from_millis(40));
            }
            assert!(daemon_alive());
            let a = Client::discover().unwrap();
            let b = Client::discover().unwrap();
            let view = a.open_session(&ws, None).unwrap();
            let again = b.open_session(&ws, Some(&view.meta.id)).unwrap();
            assert_eq!(view.meta.id, again.meta.id);
            let rx_a = a.subscribe(&view.meta.id, 0).unwrap();
            let rx_b = b.subscribe(&view.meta.id, 0).unwrap();
            a.prompt(
                &view.meta.id,
                &PromptReq {
                    prompt: "ping".into(),
                    model: None,
                    mode: None,
                    plan_mode: false,
                    perm_mode: None,
                    dry_run: true,
                },
            )
            .unwrap();
            let mut saw_a = false;
            let mut saw_b = false;
            for _ in 0..40 {
                if rx_a.try_recv().is_ok() {
                    saw_a = true;
                }
                if rx_b.try_recv().is_ok() {
                    saw_b = true;
                }
                if saw_a && saw_b {
                    break;
                }
                thread::sleep(Duration::from_millis(50));
            }
            assert!(saw_a && saw_b);
            let _ = stop_daemon();
            for _ in 0..30 {
                if !daemon_alive() {
                    break;
                }
                thread::sleep(Duration::from_millis(40));
            }
        });
    }
}
