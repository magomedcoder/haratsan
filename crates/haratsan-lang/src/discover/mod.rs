use crate::adapter;
use anyhow::Result;
use haratsan_core::model::ProjectProfile;
use std::path::Path;

pub fn discover(path: &Path) -> Result<ProjectProfile> {
    let root = adapter::find_project_root(path)?;
    let root = root.canonicalize().unwrap_or(root);
    adapter::discover(&root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use haratsan_core::model::Language;
    use std::path::Path;

    fn write_rust(dir: &Path) {
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname=\"d\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[lib]\npath=\"src/lib.rs\"\n",
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            "pub fn add(a:i32,b:i32)->i32{a+b}\n",
        )
        .unwrap();
    }

    fn write_ts(dir: &Path) {
        std::fs::write(
            dir.join("package.json"),
            r#"{"name":"ts_demo","devDependencies":{"vitest":"^2.1.0"}}"#,
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/math.ts"),
            "export function add(a:number,b:number){return a+b}\n",
        )
        .unwrap();
    }

    #[test]
    fn discovers_rust_fixture() {
        let dir = tempfile::tempdir().unwrap();
        write_rust(dir.path());
        let profile = discover(dir.path()).unwrap();
        assert_eq!(profile.language, Language::Rust);
        assert!(profile.supported);
        assert_eq!(profile.test_command, "cargo test");
        assert!(profile.capabilities.unit);
    }

    #[test]
    fn discovers_ts_fixture() {
        let dir = tempfile::tempdir().unwrap();
        write_ts(dir.path());
        let profile = discover(dir.path()).unwrap();
        assert!(matches!(
            profile.language,
            Language::TypeScript | Language::JavaScript
        ));
        assert_eq!(profile.unit_framework.as_deref(), Some("vitest"));
    }

    fn write_go(dir: &Path) {
        std::fs::write(
            dir.join("go.mod"),
            "module example.com/go_demo\n\ngo 1.22\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("math.go"),
            "package godemo\nfunc Add(a, b int) int { return a + b }\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("math_test.go"),
            "package godemo\nimport \"testing\"\nfunc TestAdd(t *testing.T) { if Add(2,3)!=5 { t.Fatal(\"add\") } }\n",
        )
        .unwrap();
    }

    fn write_python(dir: &Path) {
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join("tests")).unwrap();
        std::fs::write(
            dir.join("pyproject.toml"),
            "[project]\nname=\"python_demo\"\nversion=\"0.1.0\"\n[tool.pytest.ini_options]\npythonpath=[\"src\"]\n",
        )
        .unwrap();
        std::fs::write(dir.join("src/mathutil.py"), "def add(a,b): return a+b\n").unwrap();
        std::fs::write(
            dir.join("tests/test_add.py"),
            "from mathutil import add\ndef test_add():\n    assert add(2,3)==5\n",
        )
        .unwrap();
    }

    #[test]
    fn discovers_go_and_python_fixtures() {
        let go = tempfile::tempdir().unwrap();
        write_go(go.path());
        let go_profile = discover(go.path()).unwrap();
        assert_eq!(go_profile.language, Language::Go);
        assert!(go_profile.supported);

        let py = tempfile::tempdir().unwrap();
        write_python(py.path());
        let py_profile = discover(py.path()).unwrap();
        assert_eq!(py_profile.language, Language::Python);
        assert!(py_profile.supported);
    }
}
