use haratsan_core::config::Config;
use haratsan_core::model::TestKind;
use haratsan_lang::discover::discover;
use haratsan_pipeline::plan::{PlanOptions, build_plan_with};
use haratsan_pipeline::plan_store::{load_plan, save_plan};
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_haratsan"))
}

fn with_isolated_home(cmd: &mut Command, home: &Path) {
    cmd.env("HARATSAN_HOME", home);
}

fn isolated_config(home: &Path) -> Config {
    unsafe { std::env::set_var("HARATSAN_HOME", home) };
    Config::load().expect("config load")
}

fn write_rust_demo(dir: &std::path::Path) {
    std::fs::write(
        dir.join("Cargo.toml"),
        r#"[package]
name = "rust_demo"
version = "0.1.0"
edition = "2021"
[lib]
path = "src/lib.rs"
"#,
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::create_dir_all(dir.join("testdata")).unwrap();
    std::fs::write(
        dir.join("src/lib.rs"),
        r#"pub fn add(a: i32, b: i32) -> i32 { a + b }
pub fn multiply(a: i32, b: i32) -> i32 { a * b }
pub fn classify(n: i32) -> &'static str {
    if n < 0 { "negative" } else if n == 0 { "zero" } else { "positive" }
}
pub fn read_config(path: &std::path::Path) -> std::io::Result<String> {
    Ok(std::fs::read_to_string(path)?.trim().to_string())
}
pub fn lookup_port(name: &str) -> Option<u16> {
    match name { "http" => Some(8080), "https" => Some(8443), _ => None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_works() { assert_eq!(add(2, 3), 5); }
}
"#,
    )
    .unwrap();
    std::fs::write(dir.join("testdata/app.conf"), "mode=demo\n").unwrap();
}

fn write_go_demo(dir: &std::path::Path) {
    std::fs::write(
        dir.join("go.mod"),
        "module example.com/go_demo\n\ngo 1.22\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("math.go"),
        r#"package godemo
import "os"
func Add(a, b int) int { return a + b }
func Multiply(a, b int) int { return a * b }
func ReadLabel(path string) (string, error) {
    b, err := os.ReadFile(path)
    if err != nil { return "", err }
    return string(b), nil
}
"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("math_test.go"),
        "package godemo\nimport \"testing\"\nfunc TestAdd(t *testing.T) { if Add(2,3)!=5 { t.Fatal(\"add\") } }\n",
    )
    .unwrap();
}

fn write_python_demo(dir: &std::path::Path) {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::create_dir_all(dir.join("tests")).unwrap();
    std::fs::write(
        dir.join("pyproject.toml"),
        "[project]\nname=\"python_demo\"\nversion=\"0.1.0\"\n[tool.pytest.ini_options]\npythonpath=[\"src\"]\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/mathutil.py"),
        "def add(a,b): return a+b\ndef multiply(a,b): return a*b\ndef read_label(path):\n    with open(path) as f: return f.read().strip()\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("tests/test_add.py"),
        "from mathutil import add\ndef test_add():\n    assert add(2,3)==5\n",
    )
    .unwrap();
}

#[test]
fn scan_rust_project() {
    let dir = tempfile::tempdir().unwrap();
    write_rust_demo(dir.path());
    let profile = discover(dir.path()).unwrap();
    assert_eq!(profile.language.as_str(), "rust");
    assert!(profile.test_command.contains("cargo test"));
    assert!(profile.supported);
    assert!(!profile.capabilities.list().is_empty() || profile.has_existing_tests);
}

#[test]
fn scan_detects_other_languages() {
    type DemoWriter = Box<dyn Fn(&std::path::Path)>;
    let cases: &[(&str, DemoWriter)] = &[
        ("go", Box::new(write_go_demo)),
        ("python", Box::new(write_python_demo)),
    ];
    for (lang, write) in cases {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path());
        let profile = discover(dir.path()).unwrap();
        assert_eq!(profile.language.as_str(), *lang, "{lang}");
        assert!(profile.supported, "{lang}");
    }
}

#[test]
fn plan_unit_skips_covered_add() {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    write_rust_demo(dir.path());
    let profile = discover(dir.path()).unwrap();
    let config = isolated_config(home.path());
    let plan = build_plan_with(&profile, &config, TestKind::Unit, &PlanOptions::default()).unwrap();
    let names: Vec<_> = plan
        .items
        .iter()
        .map(|i| i.gap.symbol.name.as_str())
        .collect();
    assert!(
        names.iter().any(|n| n.contains("multiply")),
        "expected multiply in plan, got {names:?}"
    );
    assert!(
        !names.contains(&"add"),
        "covered add should be skipped, got {names:?}"
    );
}

#[test]
fn help_lists_utilities_not_legacy_pipelines() {
    let out = Command::new(bin()).args(["--help"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("doctor"), "{stdout}");
    assert!(
        stdout.contains("models") || stdout.contains("version"),
        "{stdout}"
    );
    assert!(!stdout.contains("\n  test "), "{stdout}");
    assert!(!stdout.contains("\n  agent "), "{stdout}");
    assert!(!stdout.contains("\n  chat "), "{stdout}");
    assert!(!stdout.contains("\n  security "), "{stdout}");
    assert!(!stdout.contains("\n  wiki "), "{stdout}");
}

#[test]
fn doctor_runs_on_rust_demo() {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    write_rust_demo(dir.path());
    let mut cmd = Command::new(bin());
    with_isolated_home(&mut cmd, home.path());
    let out = cmd
        .args(["doctor", dir.path().to_str().unwrap()])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("haratsan doctor") || stdout.contains("toolchain"),
        "{stdout}"
    );
}

#[test]
fn plan_show_after_plan() {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    write_rust_demo(dir.path());
    let profile = discover(dir.path()).unwrap();
    let config = isolated_config(home.path());
    let plan = build_plan_with(&profile, &config, TestKind::Unit, &PlanOptions::default()).unwrap();
    save_plan(dir.path(), &plan).unwrap();
    let loaded = load_plan(dir.path()).unwrap();
    assert_eq!(loaded.items.len(), plan.items.len());
}
