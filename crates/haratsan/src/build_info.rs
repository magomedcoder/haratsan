pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const NAME: &str = env!("CARGO_PKG_NAME");

pub const COMMIT: &str = match option_env!("HARATSAN_BUILD_COMMIT") {
    Some(commit) => commit,
    None => "unknown",
};

pub const RUSTC: &str = match option_env!("HARATSAN_BUILD_RUSTC") {
    Some(rustc) => rustc,
    None => "unknown",
};

pub const PROFILE: &str = match option_env!("HARATSAN_BUILD_PROFILE") {
    Some(profile) => profile,
    None => "unknown",
};

pub const TARGET: &str = match option_env!("HARATSAN_BUILD_TARGET") {
    Some(target) => target,
    None => "unknown",
};

fn is_known() -> bool {
    COMMIT != "unknown" && !COMMIT.is_empty()
}

pub fn id() -> &'static str {
    static ID: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ID.get_or_init(|| {
        if is_known() {
            format!("{VERSION} ({COMMIT})")
        } else {
            VERSION.to_string()
        }
    })
}

pub fn json() -> serde_json::Value {
    serde_json::json!({
        "name": NAME,
        "version": VERSION,
        "commit": COMMIT,
        "build": id(),
        "rustc": RUSTC,
        "profile": PROFILE,
        "target": TARGET,
    })
}
