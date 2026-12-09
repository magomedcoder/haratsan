use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub const PROPOSE_PLAN: &str = "propose_plan";

pub fn plan_mode_allows(name: &str) -> bool {
    matches!(
        name,
        "read_file"
            | "list_dir"
            | "glob"
            | "grep"
            | "show_file"
            | "expand_context"
            | "project_map"
            | "outline_file"
            | "find_symbol"
            | "find_definition"
            | "find_references"
            | "graph_lookup"
            | "graph_callers"
            | "graph_callees"
            | "graph_path"
            | "graph_neighbors"
            | "semantic_search"
            | "lexical_search"
            | "prepare_edit_context"
            | "explore_project"
            | "index_status"
            | "changed_symbols"
            | "scan_project"
            | "git_status"
            | "git_diff"
            | "git_log"
            | "git_show"
            | "fetch_url"
            | "browse"
            | "web_search"
            | "use_skill"
            | "knowledge"
            | "wiki_search"
            | "wiki_scenario_list"
            | "convert_document"
            | PROPOSE_PLAN
    ) || name.starts_with("mcp_")
}

#[derive(Clone, Default)]
pub struct PlanState {
    on: Arc<AtomicBool>,

    last_plan: Arc<Mutex<Option<String>>>,
    approved: Arc<AtomicBool>,
}

impl PlanState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn enabled(&self) -> bool {
        self.on.load(Ordering::Relaxed)
    }

    pub fn set_enabled(&self, on: bool) {
        self.on.store(on, Ordering::Relaxed);
        if on {
            self.approved.store(false, Ordering::Relaxed);
        }
    }

    pub fn toggle(&self) -> bool {
        let next = !self.enabled();
        self.set_enabled(next);
        next
    }

    pub fn is_approved(&self) -> bool {
        self.approved.load(Ordering::Relaxed)
    }

    pub fn approve(&self) {
        self.approved.store(true, Ordering::Relaxed);
        self.on.store(false, Ordering::Relaxed);
    }

    pub fn reject(&self) {
        self.approved.store(false, Ordering::Relaxed);
        if let Ok(mut g) = self.last_plan.lock() {
            *g = None;
        }
    }

    pub fn set_pending_plan(&self, plan: String) {
        if let Ok(mut g) = self.last_plan.lock() {
            *g = Some(plan);
        }
        self.approved.store(false, Ordering::Relaxed);
    }

    pub fn take_pending_plan(&self) -> Option<String> {
        self.last_plan.lock().ok().and_then(|mut g| g.take())
    }

    pub fn peek_pending_plan(&self) -> Option<String> {
        self.last_plan.lock().ok().and_then(|g| g.clone())
    }
}

#[derive(Clone, Default)]
pub struct PendingQueue {
    items: Arc<Mutex<Vec<String>>>,
}

impl PendingQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&self, item: String) {
        if let Ok(mut g) = self.items.lock() {
            g.push(item);
        }
    }

    pub fn list(&self) -> Vec<(usize, String)> {
        self.items
            .lock()
            .map(|g| {
                g.iter()
                    .enumerate()
                    .map(|(i, s)| (i + 1, s.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn delete(&self, one_based: usize) -> bool {
        let Ok(mut g) = self.items.lock() else {
            return false;
        };
        if one_based == 0 || one_based > g.len() {
            return false;
        }
        g.remove(one_based - 1);
        true
    }

    pub fn pop_front(&self) -> Option<String> {
        self.items.lock().ok().and_then(|mut g| {
            if g.is_empty() {
                None
            } else {
                Some(g.remove(0))
            }
        })
    }

    pub fn clear(&self) {
        if let Ok(mut g) = self.items.lock() {
            g.clear();
        }
    }

    pub fn len(&self) -> usize {
        self.items.lock().map(|g| g.len()).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
