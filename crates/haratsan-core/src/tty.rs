use std::sync::atomic::{AtomicBool, Ordering};

static TUI_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn is_active() -> bool {
    TUI_ACTIVE.load(Ordering::SeqCst)
}

pub fn set_active(v: bool) {
    TUI_ACTIVE.store(v, Ordering::SeqCst);
    if v {
        capture_stderr();
    } else {
        release_stderr();
    }
}

pub fn reset_sigpipe() {
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}

fn capture_stderr() {
    #[cfg(unix)]
    unix_stderr::capture();
}

fn release_stderr() {
    #[cfg(unix)]
    unix_stderr::release();
}

pub struct ErrorLog {
    file: std::fs::File,
    pending: Vec<u8>,
}

impl ErrorLog {
    pub fn open() -> std::io::Result<Self> {
        Self::open_in(&crate::config::haratsan_home().join("logs"))
    }

    fn open_in(dir: &std::path::Path) -> std::io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("tui.log"))?;
        Ok(Self {
            file,
            pending: Vec::new(),
        })
    }

    fn write_pending_lines(&mut self) -> std::io::Result<()> {
        while let Some(pos) = self.pending.iter().position(|&b| b == b'\n') {
            let mut line = self.pending.drain(..=pos).collect::<Vec<_>>();
            if line.last() == Some(&b'\n') {
                line.pop();
            }
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            let text = String::from_utf8_lossy(&line);
            if is_error_line(&text) {
                std::io::Write::write_all(&mut self.file, text.as_bytes())?;
                std::io::Write::write_all(&mut self.file, b"\n")?;
            }
        }
        Ok(())
    }
}

impl std::io::Write for ErrorLog {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.pending.extend_from_slice(buf);
        self.write_pending_lines()?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        if !self.pending.is_empty() {
            let text = String::from_utf8_lossy(&self.pending).into_owned();
            self.pending.clear();
            if is_error_line(&text) {
                std::io::Write::write_all(&mut self.file, text.as_bytes())?;
                std::io::Write::write_all(&mut self.file, b"\n")?;
            }
        }
        std::io::Write::flush(&mut self.file)
    }
}

pub fn is_error_line(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.contains("error")
        || lower.contains("panic")
        || lower.contains("fatal")
        || lower.contains("failed")
}

#[cfg(unix)]
mod unix_stderr {
    use std::fs::{File, OpenOptions};
    use std::io::{BufRead, BufReader, Write};
    use std::os::fd::FromRawFd;
    use std::sync::Mutex;
    use std::thread::{self, JoinHandle};

    struct State {
        saved: Option<i32>,
        reader: Option<JoinHandle<()>>,
    }

    static STATE: Mutex<State> = Mutex::new(State {
        saved: None,
        reader: None,
    });

    pub fn capture() {
        let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if state.saved.is_some() {
            return;
        }
        let dir = crate::config::haratsan_home().join("logs");
        let _ = std::fs::create_dir_all(&dir);
        let Ok(log) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("tui.log"))
        else {
            return;
        };
        let mut fds = [0; 2];
        unsafe {
            if libc::pipe(fds.as_mut_ptr()) != 0 {
                return;
            }
            let saved = libc::dup(libc::STDERR_FILENO);
            if saved < 0 {
                libc::close(fds[0]);
                libc::close(fds[1]);
                return;
            }
            if libc::dup2(fds[1], libc::STDERR_FILENO) < 0 {
                libc::close(saved);
                libc::close(fds[0]);
                libc::close(fds[1]);
                return;
            }
            libc::close(fds[1]);
            let reader = File::from_raw_fd(fds[0]);
            let handle = thread::Builder::new()
                .name("haratsan-tui-log".into())
                .spawn(move || drain_errors(reader, log));
            match handle {
                Ok(handle) => {
                    state.saved = Some(saved);
                    state.reader = Some(handle);
                }
                Err(_) => {
                    libc::dup2(saved, libc::STDERR_FILENO);
                    libc::close(saved);
                }
            }
        }
    }

    fn drain_errors(reader: File, mut log: File) {
        let buf = BufReader::new(reader);
        for line in buf.lines() {
            let Ok(line) = line else {
                break;
            };
            if super::is_error_line(&line) {
                let _ = writeln!(log, "{line}");
            }
        }
    }

    pub fn release() {
        let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(saved) = state.saved.take() else {
            return;
        };
        unsafe {
            libc::dup2(saved, libc::STDERR_FILENO);
            libc::close(saved);
        }
        if let Some(reader) = state.reader.take() {
            let _ = reader.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_error_line;

    #[test]
    fn keeps_error_lines() {
        assert!(is_error_line(
            "2026-12-24T00:00:00Z ERROR haratsan: request failed"
        ));
        assert!(is_error_line("ERROR (VoskAPI:Failed)"));
        assert!(is_error_line("thread panicked at src/main.rs"));
    }

    #[test]
    fn drops_audio_diagnostics() {
        assert!(!is_error_line(
            "ALSA lib pcm_oss.c:397:(_snd_pcm_oss_open) Cannot open device /dev/dsp"
        ));
        assert!(!is_error_line(
            "LOG (VoskAPI:ReadDataFiles():model.cc:213) Decoding params beam=10"
        ));
        assert!(!is_error_line(
            "2026-12-24T00:00:00Z  INFO ort::logging: Session Options"
        ));
        assert!(!is_error_line(
            "2026-12-23T23:29:07.588201Z  INFO haratsan_providers::openai_compat: запрос к llm"
        ));
    }

    #[test]
    fn error_log_keeps_only_errors() {
        use super::ErrorLog;
        use std::io::Write;

        let home = tempfile::tempdir().unwrap();
        {
            let mut log = ErrorLog::open_in(home.path()).unwrap();
            writeln!(
                log,
                "2026-12-24T00:00:00Z  INFO ort::logging: Session Options"
            )
            .unwrap();
            writeln!(
                log,
                "ALSA lib pcm_dmix.c: The dmix plugin supports only playback"
            )
            .unwrap();
            writeln!(log, "2026-12-24T00:00:00Z ERROR haratsan: request failed").unwrap();
            log.flush().unwrap();
        }
        let text = std::fs::read_to_string(home.path().join("tui.log")).unwrap();
        assert_eq!(
            text,
            "2026-12-24T00:00:00Z ERROR haratsan: request failed\n"
        );
    }
}
