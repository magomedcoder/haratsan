#![allow(
    clippy::too_many_arguments,
    clippy::needless_range_loop,
    clippy::obfuscated_if_else,
    clippy::ptr_arg,
    clippy::collapsible_if
)]

pub mod config;
pub mod db;
pub mod diff;
pub mod error;
pub mod failure;
pub mod format;
pub mod gate;
pub mod i18n;
pub mod model;
pub mod security;
pub mod shell_parse;
pub mod stacktrace;
pub mod store;
pub mod system;
pub mod tty;
pub mod ui_target;
