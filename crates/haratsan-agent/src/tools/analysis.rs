use super::{Tool, ToolKind, arg_str, arg_str_opt, truncate};
use crate::AgentContext;
use anyhow::Result;
use haratsan_analysis::index_service::SearchMode;
use haratsan_analysis::{
    AnalysisHit, changed, context, format_hits_json, graph, index_service, map, retrieval, search,
    semantic, truncate_hits,
};
use haratsan_core::i18n::{self, Msg};
use haratsan_lang::index;
use serde_json::{Value, json};

fn load_symbols(ctx: &AgentContext) -> Result<Vec<haratsan_core::model::Symbol>> {
    if !ctx.config.analysis.index {
        return Ok(vec![]);
    }
    index::index_symbols(&ctx.profile)
}

pub struct ProjectMapTool;
impl Tool for ProjectMapTool {
    fn name(&self) -> &str {
        "project_map"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolProjectMap)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "depth": {"type": "integer", "description": "Глубина дерева (по умолчанию 4)"},
                "fresh": {"type": "boolean", "description": "Игнорировать кэш"}
            }
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let depth = args.get("depth").and_then(|v| v.as_u64()).unwrap_or(4) as usize;
        let fresh = args.get("fresh").and_then(|v| v.as_bool()).unwrap_or(false);
        let m = if fresh {
            map::build_project_map_fresh(&ctx.profile.root, depth)?
        } else {
            map::build_project_map(&ctx.profile.root, depth)?
        };
        let text = map::render_map_compact(&m, ctx.config.analysis.max_map_tokens);
        ctx.audit.record("project_map", ".", "ok");
        Ok(text)
    }
}

pub struct OutlineFile;
impl Tool for OutlineFile {
    fn name(&self) -> &str {
        "outline_file"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolOutlineFile)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"}
            },
            "required": ["path"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let path = arg_str(args, "path")?;
        let symbols = load_symbols(ctx)?;
        let hits = search::outline_file(&symbols, std::path::Path::new(&path));
        ctx.audit
            .record("outline_file", &path, &format!("{} syms", hits.len()));
        Ok(context::outline_as_text(&hits))
    }
}

pub struct FindSymbol;
impl Tool for FindSymbol {
    fn name(&self) -> &str {
        "find_symbol"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolFindSymbol)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {"type": "string"},
                "kind": {"type": "string"},
                "file": {"type": "string"},
                "module": {"type": "string"},
                "visibility": {"type": "string"},
                "include_tests": {"type": "boolean"},
                "max": {"type": "integer"}
            },
            "required": ["name"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let name = arg_str(args, "name")?;
        let max = args.get("max").and_then(|v| v.as_u64()).unwrap_or(20) as usize;
        let q = search::SymbolQuery {
            name: name.clone(),
            kind: arg_str_opt(args, "kind"),
            file: arg_str_opt(args, "file"),
            module: arg_str_opt(args, "module"),
            visibility: arg_str_opt(args, "visibility"),
            include_tests: args
                .get("include_tests")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            max,
        };
        let symbols = load_symbols(ctx)?;
        let mut hits = search::find_symbol(&symbols, &q);
        if let Ok(lex) = index_service::IndexService::search(
            &ctx.profile.root,
            &name,
            SearchMode::Lexical,
            &ctx.config.analysis,
            Some(&ctx.config.llm),
            max,
        ) {
            for h in lex {
                if hits.iter().any(|x| {
                    x.path.to_string_lossy() == h.file && x.symbol.as_deref() == h.symbol.as_deref()
                }) {
                    continue;
                }
                hits.push(AnalysisHit {
                    path: std::path::PathBuf::from(&h.file),
                    start_line: h.start_line,
                    end_line: h.end_line,
                    symbol: h.symbol,
                    kind: h.kind,
                    signature: None,
                    score: h.score,
                    why: h.why,
                    snippet: None,
                });
            }
        }
        hits.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let (shown, trunc) = truncate_hits(&hits, max);
        haratsan_analysis::audit_index::record("find_symbol");
        ctx.audit.record("find_symbol", &name, "ok");
        Ok(format_hits_json(&shown, trunc))
    }
}

pub struct FindDefinition;
impl Tool for FindDefinition {
    fn name(&self) -> &str {
        "find_definition"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolFindDefinition)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {"type": "string"},
                "preview": {"type": "boolean"}
            },
            "required": ["name"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let name = arg_str(args, "name")?;
        let preview = args
            .get("preview")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let symbols = load_symbols(ctx)?;
        let Some(mut hit) = search::find_definition(&symbols, &name) else {
            ctx.audit.record("find_definition", &name, "miss");
            return Ok(format!(
                r#"{{"hits":[],"count":0,"note":"not found: {name}"}}"#
            ));
        };
        if preview {
            if let Ok(snip) = context::read_range(
                &ctx.profile.root,
                &hit.path.to_string_lossy(),
                hit.start_line,
                hit.end_line.min(hit.start_line + 40),
            ) {
                hit = hit.with_snippet(snip);
            }
        }
        ctx.audit.record("find_definition", &name, "ok");
        Ok(format_hits_json(std::slice::from_ref(&hit), 0))
    }
}

pub struct FindReferences;
impl Tool for FindReferences {
    fn name(&self) -> &str {
        "find_references"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolFindReferences)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {"type": "string"},
                "max": {"type": "integer"}
            },
            "required": ["name"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let name = arg_str(args, "name")?;
        let max = args.get("max").and_then(|v| v.as_u64()).unwrap_or(40) as usize;
        let symbols = load_symbols(ctx)?;
        let mut hits = Vec::new();
        if ctx.config.analysis.graph {
            let g = graph::ensure_graph(&ctx.profile.root, &symbols, true)?;
            hits.extend(graph::callers(&g, &name, 1));
        }
        if hits.is_empty() {
            hits = search::find_references_text(&ctx.profile.root, &symbols, &name, max);
        }
        let (shown, trunc) = truncate_hits(&hits, max);
        ctx.audit
            .record("find_references", &name, &format!("{} hits", shown.len()));
        Ok(format_hits_json(&shown, trunc))
    }
}

pub struct GraphLookup;
impl Tool for GraphLookup {
    fn name(&self) -> &str {
        "graph_lookup"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolGraphLookup)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {"name": {"type": "string"}},
            "required": ["name"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let name = arg_str(args, "name")?;
        let symbols = load_symbols(ctx)?;
        let g = graph::ensure_graph(&ctx.profile.root, &symbols, ctx.config.analysis.graph)?;
        let hits = graph::lookup(&g, &name);
        let (shown, trunc) = truncate_hits(&hits, 30);
        ctx.audit.record("graph_lookup", &name, "ok");
        Ok(format_hits_json(&shown, trunc))
    }
}

pub struct GraphCallers;
impl Tool for GraphCallers {
    fn name(&self) -> &str {
        "graph_callers"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolGraphCallers)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {"type": "string"},
                "depth": {"type": "integer"}
            },
            "required": ["name"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let name = arg_str(args, "name")?;
        let depth = args.get("depth").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
        let symbols = load_symbols(ctx)?;
        let g = graph::ensure_graph(&ctx.profile.root, &symbols, ctx.config.analysis.graph)?;
        let hits = graph::callers(&g, &name, depth.min(2));
        let (shown, trunc) = truncate_hits(&hits, 40);
        ctx.audit.record("graph_callers", &name, "ok");
        Ok(format_hits_json(&shown, trunc))
    }
}

pub struct GraphCallees;
impl Tool for GraphCallees {
    fn name(&self) -> &str {
        "graph_callees"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolGraphCallees)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "name": {"type": "string"},
                "depth": {"type": "integer"}
            },
            "required": ["name"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let name = arg_str(args, "name")?;
        let depth = args.get("depth").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
        let symbols = load_symbols(ctx)?;
        let g = graph::ensure_graph(&ctx.profile.root, &symbols, ctx.config.analysis.graph)?;
        let hits = graph::callees(&g, &name, depth.min(2));
        let (shown, trunc) = truncate_hits(&hits, 40);
        ctx.audit.record("graph_callees", &name, "ok");
        Ok(format_hits_json(&shown, trunc))
    }
}

pub struct GraphPath;
impl Tool for GraphPath {
    fn name(&self) -> &str {
        "graph_path"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolGraphPath)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "from": {"type": "string"},
                "to": {"type": "string"},
                "limit": {"type": "integer"}
            },
            "required": ["from", "to"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let from = arg_str(args, "from")?;
        let to = arg_str(args, "to")?;
        let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(64) as usize;
        let symbols = load_symbols(ctx)?;
        let g = graph::ensure_graph(&ctx.profile.root, &symbols, ctx.config.analysis.graph)?;
        let path = graph::shortest_path(&g, &from, &to, limit);
        ctx.audit
            .record("graph_path", &format!("{from}->{to}"), "ok");
        Ok(serde_json::to_string_pretty(
            &json!({ "path": path, "len": path.len() }),
        )?)
    }
}

pub struct GraphNeighbors;
impl Tool for GraphNeighbors {
    fn name(&self) -> &str {
        "graph_neighbors"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolGraphNeighbors)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {"name": {"type": "string"}},
            "required": ["name"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let name = arg_str(args, "name")?;
        let symbols = load_symbols(ctx)?;
        let g = graph::ensure_graph(&ctx.profile.root, &symbols, ctx.config.analysis.graph)?;
        let hits = graph::neighbors(&g, &name);
        let (shown, trunc) = truncate_hits(&hits, 40);
        ctx.audit.record("graph_neighbors", &name, "ok");
        Ok(format_hits_json(&shown, trunc))
    }
}

pub struct SemanticSearch;
impl Tool for SemanticSearch {
    fn name(&self) -> &str {
        "semantic_search"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolSemanticSearch)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "query": {"type": "string"},
                "rebuild": {"type": "boolean"}
            },
            "required": ["query"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let query = arg_str(args, "query")?;
        let rebuild = args
            .get("rebuild")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let symbols = load_symbols(ctx)?;
        if rebuild {
            let _ = semantic::build_embeddings(
                &ctx.profile.root,
                &symbols,
                &ctx.config.llm,
                &ctx.config.analysis,
            )?;
        }
        let mode = if ctx.config.analysis.embeddings {
            SearchMode::Hybrid
        } else {
            SearchMode::Lexical
        };
        match index_service::IndexService::search(
            &ctx.profile.root,
            &query,
            mode,
            &ctx.config.analysis,
            Some(&ctx.config.llm),
            ctx.config.analysis.semantic_top_k.max(1) as usize,
        ) {
            Ok(hits) if !hits.is_empty() || !ctx.config.analysis.embeddings => {
                let mapped: Vec<AnalysisHit> = hits
                    .into_iter()
                    .map(|h| AnalysisHit {
                        path: std::path::PathBuf::from(h.file),
                        start_line: h.start_line,
                        end_line: h.end_line,
                        symbol: h.symbol,
                        kind: h.kind,
                        signature: None,
                        score: h.score,
                        why: h.why,
                        snippet: None,
                    })
                    .collect();
                let (shown, trunc) =
                    truncate_hits(&mapped, ctx.config.analysis.semantic_top_k as usize);
                ctx.audit
                    .record("semantic_search", &query, "hybrid/lexical");
                Ok(format_hits_json(&shown, trunc))
            }
            _ => {
                let out = semantic::semantic_search(
                    &ctx.profile.root,
                    &query,
                    &ctx.config.llm,
                    &ctx.config.analysis,
                    &symbols,
                )?;
                ctx.audit.record("semantic_search", &query, "ok");
                Ok(out)
            }
        }
    }
}

pub struct ExpandContext;
impl Tool for ExpandContext {
    fn name(&self) -> &str {
        "expand_context"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolExpandContext)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "line": {"type": "integer"},
                "pad": {"type": "integer"}
            },
            "required": ["path", "line"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let path = arg_str(args, "path")?;
        let line = args.get("line").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
        let pad = args.get("pad").and_then(|v| v.as_u64()).unwrap_or(12) as usize;
        let symbols = load_symbols(ctx)?;
        let out = context::expand_context(&ctx.profile.root, &symbols, &path, line, pad)?;
        ctx.audit.record("expand_context", &path, "ok");
        Ok(truncate(&out, ctx.config.run.max_context_chars.min(12_000)))
    }
}

pub struct IndexStatusTool;
impl Tool for IndexStatusTool {
    fn name(&self) -> &str {
        "index_status"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolIndexStatus)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "ensure": {"type": "boolean", "description": "догнать инкрементальный индекс"},
                "rebuild": {"type": "boolean", "description": "полный rebuild всех слоёв"}
            }
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let rebuild = args
            .get("rebuild")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let ensure = args
            .get("ensure")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if rebuild {
            let _ = index_service::IndexService::rebuild(
                &ctx.profile.root,
                &ctx.config.analysis,
                Some(&ctx.config.llm),
                None,
            )?;
            let _ = index::rebuild_index(&ctx.profile)?;
        } else if ensure {
            let _ = index_service::IndexService::ensure(
                &ctx.profile.root,
                &ctx.config.analysis,
                Some(&ctx.config.llm),
                None,
            )?;
        }
        let unified =
            index_service::IndexService::status_json(&ctx.profile.root, &ctx.config.analysis);
        let symbols = index::index_status(&ctx.profile).ok();
        ctx.audit.record("index_status", ".", "ok");
        Ok(json!({
            "unified": serde_json::from_str::<Value>(&unified).unwrap_or(json!({})),
            "symbols": symbols,
        })
        .to_string())
    }
}

pub struct LexicalSearch;
impl Tool for LexicalSearch {
    fn name(&self) -> &str {
        "lexical_search"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolLexicalSearch)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "query": {"type": "string"},
                "max": {"type": "integer"}
            },
            "required": ["query"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let query = arg_str(args, "query")?;
        let max = args.get("max").and_then(|v| v.as_u64()).unwrap_or(20) as usize;
        let _ = index_service::IndexService::ensure(
            &ctx.profile.root,
            &ctx.config.analysis,
            Some(&ctx.config.llm),
            None,
        );
        let hits = index_service::IndexService::search(
            &ctx.profile.root,
            &query,
            SearchMode::Lexical,
            &ctx.config.analysis,
            Some(&ctx.config.llm),
            max,
        )?;
        let mapped: Vec<AnalysisHit> = hits
            .into_iter()
            .map(|h| AnalysisHit {
                path: std::path::PathBuf::from(h.file),
                start_line: h.start_line,
                end_line: h.end_line,
                symbol: h.symbol,
                kind: h.kind,
                signature: None,
                score: h.score,
                why: h.why,
                snippet: None,
            })
            .collect();
        let (shown, trunc) = truncate_hits(&mapped, max);
        haratsan_analysis::audit_index::record("lexical_search");
        ctx.audit.record("lexical_search", &query, "ok");
        Ok(format_hits_json(&shown, trunc))
    }
}

pub struct PrepareEditContext;
impl Tool for PrepareEditContext {
    fn name(&self) -> &str {
        "prepare_edit_context"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolPrepareEditContext)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "symbol": {"type": "string"},
                "file": {"type": "string"},
                "query": {"type": "string"},
                "budget_chars": {"type": "integer"}
            }
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let _ = index_service::IndexService::ensure(
            &ctx.profile.root,
            &ctx.config.analysis,
            Some(&ctx.config.llm),
            None,
        );
        let symbols = load_symbols(ctx)?;
        let g = if ctx.config.analysis.graph {
            graph::ensure_graph(&ctx.profile.root, &symbols, true).ok()
        } else {
            None
        };
        let m = map::build_project_map(&ctx.profile.root, 3).ok();
        let req = retrieval::EditContextRequest {
            symbol: arg_str_opt(args, "symbol"),
            file: arg_str_opt(args, "file"),
            query: arg_str_opt(args, "query"),
            budget_chars: args
                .get("budget_chars")
                .and_then(|v| v.as_u64())
                .unwrap_or(12_000) as usize,
            graph_depth: 2,
        };
        let packet = retrieval::prepare_edit_context(
            &ctx.profile.root,
            &symbols,
            g.as_ref(),
            m.as_ref(),
            &req,
        )?;
        haratsan_analysis::audit_index::record("prepare_edit_context");
        let _ = haratsan_analysis::audit_index::persist(&ctx.profile.root);
        ctx.audit.record("prepare_edit_context", ".", "ok");
        Ok(packet.text)
    }
}

pub struct ExploreProject;
impl Tool for ExploreProject {
    fn name(&self) -> &str {
        "explore_project"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolExploreProject)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "query": {"type": "string"},
                "max_files": {"type": "integer"},
                "max_symbols": {"type": "integer"}
            },
            "required": ["query"]
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let query = arg_str(args, "query")?;
        let max_files = args.get("max_files").and_then(|v| v.as_u64()).unwrap_or(8) as usize;
        let max_symbols = args
            .get("max_symbols")
            .and_then(|v| v.as_u64())
            .unwrap_or(12) as usize;
        let _ = index_service::IndexService::ensure(
            &ctx.profile.root,
            &ctx.config.analysis,
            Some(&ctx.config.llm),
            None,
        );
        let hits = index_service::IndexService::search(
            &ctx.profile.root,
            &query,
            SearchMode::Hybrid,
            &ctx.config.analysis,
            Some(&ctx.config.llm),
            max_symbols.max(max_files),
        )?;
        let mut files = Vec::new();
        let mut symbols = Vec::new();
        let mut notes = Vec::new();
        for h in hits.iter().take(max_symbols) {
            files.push(h.file.clone());
            if let Some(s) = &h.symbol {
                symbols.push(s.clone());
            }
            notes.push(format!("{} ({})", h.why, h.file));
        }
        files.sort();
        files.dedup();
        files.truncate(max_files);
        symbols.sort();
        symbols.dedup();
        let map_txt = map::build_project_map(&ctx.profile.root, 2)
            .map(|m| map::render_map_compact(&m, 400))
            .unwrap_or_default();
        let out = json!({
            "query": query,
            "files": files,
            "symbols": symbols,
            "notes": notes.into_iter().take(16).collect::<Vec<_>>(),
            "project_map_excerpt": map_txt,
        });
        ctx.audit.record("explore_project", &query, "ok");
        Ok(serde_json::to_string_pretty(&out)?)
    }
}

pub struct ChangedSymbols;
impl Tool for ChangedSymbols {
    fn name(&self) -> &str {
        "changed_symbols"
    }
    fn description(&self) -> &str {
        i18n::t(Msg::ToolChangedSymbols)
    }
    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "base": {"type": "string", "description": "git ref, напр. main или HEAD~3"},
                "impact": {"type": "boolean", "description": "добавить callers изменённых"}
            }
        })
    }
    fn kind(&self) -> ToolKind {
        ToolKind::ReadOnly
    }
    fn execute(&self, ctx: &AgentContext, args: &Value) -> Result<String> {
        let base = arg_str_opt(args, "base");
        let want_impact = args
            .get("impact")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let symbols = load_symbols(ctx)?;
        let hits = if want_impact {
            let g = graph::ensure_graph(&ctx.profile.root, &symbols, ctx.config.analysis.graph)?;
            changed::impact(&ctx.profile.root, &symbols, &g, base.as_deref())?
        } else {
            changed::changed_symbols(&ctx.profile.root, &symbols, base.as_deref())?
        };
        let (shown, trunc) = truncate_hits(&hits, 60);
        ctx.audit
            .record("changed_symbols", base.as_deref().unwrap_or("HEAD"), "ok");
        Ok(format_hits_json(&shown, trunc))
    }
}
