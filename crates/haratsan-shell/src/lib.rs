use anyhow::{Result, bail};
use haratsan_core::security::path_escapes_root;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

const STDOUT_READ_CAP: usize = 100_000;

#[derive(Debug)]
pub struct ShellOutput {
    pub status: ExitStatus,
    pub stdout: String,
    pub stderr: String,
}

pub fn run_shell(
    root: &Path,
    command: &str,
    cwd_rel: &str,
    timeout_secs: u64,
) -> Result<ShellOutput> {
    let cwd_path = Path::new(cwd_rel);
    if path_escapes_root(root, cwd_path) {
        bail!("cwd escapes workspace root: {cwd_rel}");
    }
    let timeout = timeout_secs.max(1);
    let abs_cwd = root.join(cwd_path);
    let mut child = Command::new("bash")
        .arg("-lc")
        .arg(command)
        .current_dir(&abs_cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let started = Instant::now();
    let mut out = String::new();
    if let Some(pipe) = stdout {
        for line in BufReader::new(pipe).lines().map_while(Result::ok) {
            out.push_str(&line);
            out.push('\n');
            if started.elapsed() > Duration::from_secs(timeout) {
                let _ = child.kill();
                bail!("timeout after {timeout}s");
            }
            if out.len() > STDOUT_READ_CAP {
                break;
            }
        }
    }
    let status = child.wait()?;
    let err = stderr
        .map(|p| {
            BufReader::new(p)
                .lines()
                .map_while(Result::ok)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    Ok(ShellOutput {
        status,
        stdout: out,
        stderr: err,
    })
}
