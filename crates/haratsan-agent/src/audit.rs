use std::path::Path;
use std::sync::Mutex;

#[derive(Debug, Clone)]
pub(crate) struct AuditEntry {
    pub tool: String,
    pub target: String,
    pub result: String,
}

#[derive(Debug, Default)]
pub struct AuditLog {
    inner: Mutex<Vec<AuditEntry>>,
    persisted: Mutex<usize>,
}

impl AuditLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&self, tool: &str, target: &str, result: &str) {
        if let Ok(mut g) = self.inner.lock() {
            g.push(AuditEntry {
                tool: tool.into(),
                target: target.into(),
                result: result.into(),
            });
        }
    }

    pub(crate) fn entries(&self) -> Vec<AuditEntry> {
        self.inner.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn persist(&self, root: &Path) -> anyhow::Result<()> {
        let entries = self.entries();
        let start = self.persisted.lock().map(|g| *g).unwrap_or(0);
        for e in entries.iter().skip(start) {
            haratsan_core::db::audit_append(
                root, None, "tool", &e.tool, &e.target, &e.result, None,
            )?;
        }
        if let Ok(mut g) = self.persisted.lock() {
            *g = entries.len();
        }
        Ok(())
    }

    pub fn summary(&self) -> String {
        use haratsan_core::i18n::{self, Msg};
        let entries = self.entries();
        if entries.is_empty() {
            return i18n::t(Msg::AuditEmpty).into();
        }
        let mut lines = vec![i18n::tr(
            Msg::AuditHeader,
            &[("n", &entries.len().to_string())],
        )];
        for e in entries.iter().rev().take(12) {
            lines.push(format!("- {} {} -> {}", e.tool, e.target, e.result));
        }
        lines.join("\n")
    }
}

impl Clone for AuditLog {
    fn clone(&self) -> Self {
        Self {
            inner: Mutex::new(self.entries()),
            persisted: Mutex::new(self.persisted.lock().map(|g| *g).unwrap_or(0)),
        }
    }
}
