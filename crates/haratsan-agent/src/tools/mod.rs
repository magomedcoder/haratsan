mod analysis;
mod docs;
mod domain;
mod fs;
mod git;
pub(crate) mod packs;
mod plan;
mod security;
mod shell;
mod wiki;

pub use packs::{ToolPack, packs_for};

use crate::AgentContext;
use anyhow::{Result, anyhow};
use haratsan_core::i18n::{self, Msg};
use haratsan_providers::ToolSpec;
use serde_json::Value;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    ReadOnly,
    Write,
    Shell,
}

pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn parameters(&self) -> Value;
    fn kind(&self) -> ToolKind;
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String>;

    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: self.name().to_string(),
            description: self.description().to_string(),
            parameters: self.parameters(),
        }
    }
}

pub struct ToolRegistry {
    tools: Vec<Arc<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new(tools: Vec<Arc<dyn Tool>>) -> Self {
        Self { tools }
    }

    pub fn specs(&self) -> Vec<ToolSpec> {
        self.tools.iter().map(|t| t.spec()).collect()
    }

    pub fn names(&self) -> Vec<String> {
        self.tools.iter().map(|t| t.name().to_string()).collect()
    }

    pub fn get(&self, name: &str) -> Option<Arc<dyn Tool>> {
        self.tools.iter().find(|t| t.name() == name).cloned()
    }
}

pub fn default_registry(ctx: &AgentContext) -> ToolRegistry {
    let packs = packs_for(ctx);
    let mut tools: Vec<Arc<dyn Tool>> = Vec::new();

    if packs::has_pack(&packs, ToolPack::Core) {
        tools.extend([
            Arc::new(fs::ReadFile) as Arc<dyn Tool>,
            Arc::new(fs::ListDir),
            Arc::new(fs::GlobFiles),
            Arc::new(fs::GrepFiles),
            Arc::new(fs::WriteFile),
            Arc::new(fs::ModifyFile),
            Arc::new(fs::ApplyPatch),
            Arc::new(fs::MoveFile),
            Arc::new(fs::DeleteFile),
            Arc::new(fs::CreateDirectory),
            Arc::new(fs::MoveDirectory),
            Arc::new(fs::DeleteDirectory),
            Arc::new(shell::RunArgv),
        ]);
        if ctx.config.run.allow_docker {
            tools.push(Arc::new(shell::DockerInfo));
        }
    }

    if packs::has_pack(&packs, ToolPack::GitRead) {
        tools.push(Arc::new(git::GitStatus));
        tools.push(Arc::new(git::GitDiff));
    }

    if packs::has_pack(&packs, ToolPack::Domain) {
        tools.extend([
            Arc::new(domain::ScanProject) as Arc<dyn Tool>,
            Arc::new(domain::BuildPlan),
            Arc::new(domain::WriteTest),
            Arc::new(domain::RunTests),
            Arc::new(domain::RepairTest),
            Arc::new(domain::DebugFailure),
        ]);
    }

    if packs::has_pack(&packs, ToolPack::Analysis) {
        tools.extend([
            Arc::new(analysis::ProjectMapTool) as Arc<dyn Tool>,
            Arc::new(analysis::OutlineFile),
            Arc::new(analysis::FindSymbol),
            Arc::new(analysis::FindDefinition),
            Arc::new(analysis::FindReferences),
            Arc::new(analysis::GraphLookup),
            Arc::new(analysis::GraphCallers),
            Arc::new(analysis::GraphCallees),
            Arc::new(analysis::GraphPath),
            Arc::new(analysis::GraphNeighbors),
            Arc::new(analysis::SemanticSearch),
            Arc::new(analysis::LexicalSearch),
            Arc::new(analysis::PrepareEditContext),
            Arc::new(analysis::ExploreProject),
            Arc::new(analysis::ExpandContext),
            Arc::new(analysis::IndexStatusTool),
            Arc::new(analysis::ChangedSymbols),
        ]);
    }

    if packs::has_pack(&packs, ToolPack::Security) {
        tools.extend([
            Arc::new(security::SecurityScan) as Arc<dyn Tool>,
            Arc::new(security::SecurityExplain),
            Arc::new(security::SecurityPatch),
        ]);
    }

    if packs::has_pack(&packs, ToolPack::Wiki) {
        tools.extend([
            Arc::new(wiki::WikiSync) as Arc<dyn Tool>,
            Arc::new(wiki::WikiSearch),
            Arc::new(wiki::WikiScenarioList),
        ]);
    }

    if packs::has_pack(&packs, ToolPack::Docs) {
        tools.extend([
            Arc::new(docs::ShowFile) as Arc<dyn Tool>,
            Arc::new(docs::ConvertDocument),
        ]);
    }

    if packs::has_pack(&packs, ToolPack::Plan) {
        tools.push(Arc::new(plan::ProposePlan));
    }

    crate::tools_ext::register_extra(&mut tools, ctx, &packs);

    if ctx.plan.enabled() {
        tools.retain(|t| crate::plan_mode::plan_mode_allows(t.name()));
        if !tools
            .iter()
            .any(|t| t.name() == crate::plan_mode::PROPOSE_PLAN)
        {
            tools.push(Arc::new(plan::ProposePlan));
        }
        tools.retain(|t| crate::plan_mode::plan_mode_allows(t.name()));
    }

    ToolRegistry::new(tools)
}

pub(crate) fn arg_str(args: &Value, key: &str) -> Result<String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| anyhow!(i18n::tr(Msg::ErrToolArgRequired, &[("key", key)])))
}

pub(crate) fn arg_str_opt(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

pub(crate) fn arg_bool(args: &Value, key: &str, default: bool) -> bool {
    args.get(key).and_then(|v| v.as_bool()).unwrap_or(default)
}

pub(crate) fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max).collect();
        format!("{t}\n... truncated ({max} chars)")
    }
}
