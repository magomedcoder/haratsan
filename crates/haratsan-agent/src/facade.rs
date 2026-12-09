use crate::AgentContext;
use anyhow::Result;
use haratsan_core::model::{TestKind, TestPlan};
use haratsan_pipeline::plan::{PlanOptions, build_plan_with};
use haratsan_pipeline::plan_store::save_plan;
use std::path::Path;

pub fn build_plan(ctx: &AgentContext, kind: TestKind) -> Result<TestPlan> {
    build_plan_with(&ctx.profile, &ctx.config, kind, &PlanOptions::default())
}

pub fn build_and_save_plan(ctx: &AgentContext, kind: TestKind) -> Result<TestPlan> {
    let plan = build_plan(ctx, kind)?;
    save_plan(&ctx.profile.root, &plan)?;
    Ok(plan)
}

pub fn resolve_symbol_attach(root: &Path, name: &str) -> Option<(String, String)> {
    let analysis = haratsan_core::config::AnalysisConfig::default();
    let _ = haratsan_analysis::index_service::IndexService::ensure(root, &analysis, None, None);
    if let Ok(hits) = haratsan_analysis::index_service::IndexService::search(
        root,
        name,
        haratsan_analysis::index_service::SearchMode::Lexical,
        &analysis,
        None,
        1,
    ) {
        if let Some(h) = hits.into_iter().next() {
            let preview = haratsan_analysis::context::read_range(
                root,
                &h.file,
                h.start_line,
                h.end_line.min(h.start_line + 40),
            )
            .unwrap_or_default();
            let label = format!(
                "{}#L{}-{}",
                h.file,
                h.start_line,
                h.end_line.min(h.start_line + 40)
            );
            return Some((label, preview));
        }
    }
    let profile = haratsan_lang::discover::discover(root).ok()?;
    let symbols = haratsan_lang::index::index_symbols(&profile).ok()?;
    let q = haratsan_analysis::search::SymbolQuery {
        name: name.into(),
        max: 1,
        ..Default::default()
    };
    let hit = haratsan_analysis::search::find_symbol(&symbols, &q)
        .into_iter()
        .next()?;
    let path = hit.path.to_string_lossy().to_string();
    let preview = haratsan_analysis::context::read_range(
        root,
        &path,
        hit.start_line,
        hit.end_line.min(hit.start_line + 40),
    )
    .unwrap_or_default();
    let label = format!(
        "{}#L{}-{}",
        path,
        hit.start_line,
        hit.end_line.min(hit.start_line + 40)
    );
    Some((label, preview))
}
