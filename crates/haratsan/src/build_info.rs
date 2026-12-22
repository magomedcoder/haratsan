pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const TARGET: &str = match option_env!("HARATSAN_BUILD_TARGET") {
    Some(target) => target,
    None => "unknown",
};
