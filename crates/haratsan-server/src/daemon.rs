use crate::client::{daemon_alive, stop_daemon};
use crate::paths::{self, daemon_log_path, daemon_sock_path};
use crate::proto::DaemonInfo;
use crate::runtime::Runtime;
use anyhow::{Context, Result, bail};
use std::fs::{self, OpenOptions};
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

static STOP: AtomicBool = AtomicBool::new(false);

pub fn request_stop() {
    STOP.store(true, Ordering::SeqCst);
}

pub fn start_background() -> Result<DaemonInfo> {
    if daemon_alive() {
        return paths::read_info();
    }
    paths::clear_info();
    let exe = std::env::current_exe()?;
    fs::create_dir_all(haratsan_core::config::haratsan_home().join("logs"))?;
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(daemon_log_path())?;
    let err = log.try_clone()?;
    let mut cmd = Command::new(exe);
    cmd.args(["daemon", "--foreground"])
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(err));
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    cmd.spawn().context("start daemon")?;
    for _ in 0..50 {
        if daemon_alive() {
            return paths::read_info();
        }
        thread::sleep(Duration::from_millis(50));
    }
    bail!("daemon did not start")
}

pub fn ensure() -> Result<DaemonInfo> {
    if daemon_alive() {
        paths::read_info()
    } else {
        start_background()
    }
}

pub fn run_foreground() -> Result<()> {
    if daemon_alive() {
        bail!("daemon already running");
    }
    fs::create_dir_all(haratsan_core::config::haratsan_home())?;
    fs::create_dir_all(haratsan_core::config::haratsan_home().join("logs"))?;
    paths::clear_info();
    STOP.store(false, Ordering::SeqCst);
    let runtime = Runtime::new();
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let addr = listener.local_addr()?;
    let http = format!("http://{addr}");

    #[cfg(unix)]
    let socket = {
        use std::os::unix::net::UnixListener;
        let path = daemon_sock_path();
        let _ = fs::remove_file(&path);
        let unix = UnixListener::bind(&path)?;
        let rt = std::sync::Arc::clone(&runtime);
        thread::spawn(move || {
            for stream in unix.incoming().flatten() {
                let rt = std::sync::Arc::clone(&rt);
                thread::spawn(move || rt.handle(crate::http::Stream::Unix(stream)));
            }
        });
        Some(path.display().to_string())
    };
    #[cfg(not(unix))]
    let socket = None;

    let info = DaemonInfo {
        pid: std::process::id(),
        http: http.clone(),
        socket,
    };
    paths::write_info(&info)?;
    eprintln!("haratsan daemon {http}");

    let rt = std::sync::Arc::clone(&runtime);
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let rt = std::sync::Arc::clone(&rt);
            thread::spawn(move || rt.handle(crate::http::Stream::Tcp(stream)));
        }
    });

    while !STOP.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(100));
    }
    paths::clear_info();
    Ok(())
}

pub fn stop() -> Result<()> {
    stop_daemon()
}

pub fn status() -> Result<Option<DaemonInfo>> {
    if daemon_alive() {
        Ok(Some(paths::read_info()?))
    } else {
        Ok(None)
    }
}

pub fn resolve_mode(
    standalone: bool,
    server: Option<&str>,
) -> Result<Option<crate::client::Client>> {
    if standalone && server.is_some() {
        bail!("use either --standalone or --server");
    }
    if standalone {
        return Ok(None);
    }
    if let Some(url) = server {
        if url.trim().is_empty() {
            ensure()?;
            return Ok(Some(crate::client::Client::discover()?));
        }
        return Ok(Some(crate::client::Client::connect(url)?));
    }
    if daemon_alive() {
        return Ok(Some(crate::client::Client::discover()?));
    }
    Ok(None)
}
