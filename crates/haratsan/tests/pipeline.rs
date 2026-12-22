use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_haratsan"))
}

#[test]
fn help_lists_utilities_not_legacy_pipelines() {
    let out = Command::new(bin()).args(["--help"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("version"), "{stdout}");
    assert!(stdout.contains("update"), "{stdout}");
    assert!(!stdout.contains("--format"), "{stdout}");
    assert!(!stdout.contains("\n  completions "), "{stdout}");
    assert!(!stdout.contains("\n  doctor "), "{stdout}");
    assert!(!stdout.contains("\n  models "), "{stdout}");
    assert!(!stdout.contains("\n  providers "), "{stdout}");
    assert!(!stdout.contains("\n  ui "), "{stdout}");
    assert!(!stdout.contains("\n  init "), "{stdout}");
    assert!(!stdout.contains("\n  workflow "), "{stdout}");
    assert!(!stdout.contains("\n  test "), "{stdout}");
    assert!(!stdout.contains("\n  agent "), "{stdout}");
    assert!(!stdout.contains("\n  chat "), "{stdout}");
    assert!(!stdout.contains("\n  security "), "{stdout}");
    assert!(!stdout.contains("\n  wiki "), "{stdout}");
}
