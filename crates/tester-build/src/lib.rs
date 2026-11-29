use anyhow::{Result, bail};
use std::path::Path;
use std::process::Command;

const STDOUT_CAP: usize = 10_000;
const STDERR_CAP: usize = 4_000;

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    format!("{}\n... truncated ({max} chars)", &s[..max])
}

pub fn detect(root: &Path) -> Result<(String, Vec<String>)> {
    if root.join("Cargo.toml").exists() {
        return Ok(("cargo".into(), vec!["build".into()]));
    }
    if root.join("go.mod").exists() {
        return Ok(("go".into(), vec!["build".into(), "./...".into()]));
    }
    if root.join("package.json").exists() {
        return Ok(("npm".into(), vec!["run".into(), "build".into()]));
    }
    if root.join("pyproject.toml").exists() || root.join("setup.py").exists() {
        return Ok(("python".into(), vec!["-m".into(), "build".into()]));
    }
    if root.join("CMakeLists.txt").exists() {
        return Ok((
            "cmake".into(),
            vec!["--build".into(), "build".into()],
        ));
    }
    if root.join("gradlew").exists() {
        return Ok(("./gradlew".into(), vec!["build".into()]));
    }
    if root.join("Makefile").exists() {
        return Ok(("make".into(), vec![]));
    }
    bail!("could not detect build system in {}", root.display())
}

pub fn run_build(root: &Path, extra_args: &str) -> Result<String> {
    let (bin, argv) = detect(root)?;
    let mut cmd = Command::new(&bin);
    cmd.args(&argv).current_dir(root);
    let extra = extra_args.trim();
    if !extra.is_empty() {
        for a in extra.split_whitespace() {
            cmd.arg(a);
        }
    }
    let out = cmd.output()?;
    Ok(format!(
        "cmd: {bin} {} {extra}\nstatus: {}\nstdout:\n{}\nstderr:\n{}",
        argv.join(" "),
        out.status,
        truncate(&String::from_utf8_lossy(&out.stdout), STDOUT_CAP),
        truncate(&String::from_utf8_lossy(&out.stderr), STDERR_CAP)
    ))
}
