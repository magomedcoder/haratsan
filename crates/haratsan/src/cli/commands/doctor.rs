use crate::cli::args::OutputFormat;
use anyhow::Result;
use haratsan_core::error::ExitCode;
use haratsan_core::i18n::{self, Msg};
use std::path::PathBuf;

pub(crate) fn cmd_doctor(path: &PathBuf, format: OutputFormat) -> Result<ExitCode> {
    let report = haratsan_pipeline::doctor::run_doctor(path)?;
    match format {
        OutputFormat::Json => {
            let mut v: serde_json::Value = serde_json::from_str(&report.render_json())
                .unwrap_or_else(|_| serde_json::json!({}));
            if let Some(obj) = v.as_object_mut() {
                obj.insert("build".into(), crate::build_info::json());
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".into())
            );
        }
        OutputFormat::Text => {
            print!("{}", report.render_text());
            println!("{}", i18n::t(Msg::SysSectionBuild));
            println!(
                "  {:<17}: {}",
                i18n::t(Msg::SysLabelVersion),
                crate::build_info::id()
            );
            println!(
                "  {:<17}: {}",
                i18n::t(Msg::SysLabelRustc),
                crate::build_info::RUSTC
            );
            println!(
                "  {:<17}: {}",
                i18n::t(Msg::SysLabelTarget),
                crate::build_info::TARGET
            );
        }
    }
    Ok(if report.all_ok() {
        ExitCode::OK
    } else {
        ExitCode::ERROR
    })
}
