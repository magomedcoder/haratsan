use crate::session::AgentSession;
use anyhow::Result;
use haratsan_providers::{ChatMessage, Llm};
use tracing::info;

#[derive(Debug, Clone, Default)]
pub struct CompactNote {
    pub done: String,
    pub remaining: String,
}

pub fn maybe_compact(
    llm: &dyn Llm,
    session: &mut AgentSession,
    max_chars: usize,
) -> Result<Option<CompactNote>> {
    let total: usize = session
        .messages
        .iter()
        .map(|m| m.content.as_deref().unwrap_or("").len())
        .sum();
    if total < max_chars.saturating_mul(9) / 10 || session.messages.len() < 6 {
        return Ok(None);
    }
    force_compact(llm, session)?;
    Ok(Some(compact_note(session)))
}

pub fn compact_note(session: &AgentSession) -> CompactNote {
    let structured = extract_structured_memory(&session.messages);
    let mut done = String::new();
    let mut remaining = String::new();
    let mut in_edited = false;
    let mut in_goals = false;
    for line in structured.lines() {
        if line.starts_with("edited_paths:") {
            in_edited = true;
            in_goals = false;
            continue;
        }
        if line.starts_with("goals:") {
            in_goals = true;
            in_edited = false;
            let rest = line.trim_start_matches("goals:").trim();
            if !rest.is_empty() {
                remaining = rest.to_string();
            }
            continue;
        }
        if line.starts_with("plan:") || line.starts_with("failures:") {
            in_edited = false;
            in_goals = false;
            continue;
        }
        if in_edited && line.starts_with("- ") && done.len() < 80 {
            if !done.is_empty() {
                done.push_str(", ");
            }
            done.push_str(line.trim_start_matches("- ").trim());
        }
        if in_goals && remaining.is_empty() && line.starts_with("- ") {
            remaining = line.trim_start_matches("- ").trim().to_string();
        }
    }
    if done.is_empty() {
        done = "history compacted".into();
    }
    if remaining.is_empty() {
        remaining = session
            .messages
            .iter()
            .rev()
            .find(|m| m.role == "user")
            .and_then(|m| m.content.clone())
            .unwrap_or_else(|| "continue".into())
            .chars()
            .take(80)
            .collect();
    }
    CompactNote { done, remaining }
}

pub fn force_compact(llm: &dyn Llm, session: &mut AgentSession) -> Result<()> {
    if session.messages.len() < 4 {
        return Ok(());
    }

    let total: usize = session
        .messages
        .iter()
        .map(|m| m.content.as_deref().unwrap_or("").len())
        .sum();
    info!(total, "compaction истории агента");
    let system = session
        .messages
        .first()
        .cloned()
        .unwrap_or_else(|| ChatMessage::system("Ты - haratsan agent."));
    let recent: Vec<_> = session
        .messages
        .iter()
        .rev()
        .take(4)
        .cloned()
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    let structured = extract_structured_memory(&session.messages);

    let blob: String = session
        .messages
        .iter()
        .skip(1)
        .take(session.messages.len().saturating_sub(5))
        .map(|m| {
            format!(
                "{}: {}",
                m.role,
                m.content
                    .as_deref()
                    .unwrap_or("")
                    .chars()
                    .take(400)
                    .collect::<String>()
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let summary = llm.complete(
        "Сожми историю диалога агента в краткое резюме на русском. Сохрани факты о проекте, файлах и ошибках.",
        &blob,
    )?;

    let mut memory = String::from("[сжатая история]\n");
    if !structured.is_empty() {
        memory.push_str(&structured);
        memory.push('\n');
    }
    memory.push_str(&summary);

    let mut next = vec![system, ChatMessage::user(memory)];
    next.extend(recent);
    session.messages = next;
    Ok(())
}

fn extract_structured_memory(messages: &[ChatMessage]) -> String {
    let mut goals: Vec<String> = Vec::new();
    let mut edited: Vec<String> = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    let mut plan_bits: Vec<String> = Vec::new();

    for m in messages.iter().skip(1) {
        let text = m.content.as_deref().unwrap_or("");
        if m.role == "user" {
            let line = text.lines().next().unwrap_or("").trim();
            if !line.is_empty()
                && !line.starts_with('[')
                && goals.len() < 4
                && !goals.iter().any(|g| g == line)
            {
                goals.push(line.chars().take(160).collect());
            }
        }
        for token in [
            "path:",
            "written",
            "apply_patch",
            "write_file",
            "write_test",
        ] {
            if text.contains(token) {
                for line in text.lines() {
                    let l = line.trim();
                    if (l.contains('/') || l.contains('.'))
                        && (l.contains(".rs")
                            || l.contains(".ts")
                            || l.contains(".py")
                            || l.contains(".go")
                            || l.contains(".kt")
                            || l.starts_with("path:"))
                        && edited.len() < 12
                    {
                        let clipped: String = l.chars().take(120).collect();
                        if !edited.iter().any(|e| e == &clipped) {
                            edited.push(clipped);
                        }
                    }
                }
            }
        }
        if text.contains("ok: false")
            || text.contains("still_failing")
            || text.contains("tests_run.last_error")
            || text.contains("error:")
        {
            let clipped: String = text.chars().take(220).collect();
            if failures.len() < 4 && !failures.iter().any(|f| f == &clipped) {
                failures.push(clipped);
            }
        }
        if text.contains("propose_plan")
            || text.contains("plan.json")
            || text.contains("tests_run.")
            || text.contains("# Plan")
        {
            let clipped: String = text.chars().take(200).collect();
            if plan_bits.len() < 3 && !plan_bits.iter().any(|p| p == &clipped) {
                plan_bits.push(clipped);
            }
        }
    }

    let mut out = Vec::new();
    if !goals.is_empty() {
        out.push(format!("goals:\n- {}", goals.join("\n- ")));
    }
    if !plan_bits.is_empty() {
        out.push(format!("plan:\n- {}", plan_bits.join("\n- ")));
    }
    if !edited.is_empty() {
        out.push(format!("edited_paths:\n- {}", edited.join("\n- ")));
    }
    if !failures.is_empty() {
        out.push(format!("failures:\n- {}", failures.join("\n- ")));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::extract_structured_memory;
    use haratsan_providers::ChatMessage;

    #[test]
    fn structured_memory_keeps_goal_and_path() {
        let msgs = vec![
            ChatMessage::system("sys"),
            ChatMessage::user("add unit tests for parser"),
            ChatMessage::tool("1", "path: src/parser.rs\nwritten".to_string()),
            ChatMessage::tool("2", "ok: false\nerror: assert failed".to_string()),
        ];
        let mem = extract_structured_memory(&msgs);
        assert!(mem.contains("goals:"));
        assert!(mem.contains("parser"));
        assert!(mem.contains("failures:"));
    }
}
