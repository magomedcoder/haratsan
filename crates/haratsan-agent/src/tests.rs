use crate::agent_loop::{AgentLoop, AgentOptions};
use crate::session::AgentSession;
use crate::tools::ToolRegistry;
use crate::{AgentContext, AuditLog, PermissionPolicy};
use haratsan_core::config::Config;
use haratsan_core::model::{Capabilities, Language, ProjectProfile, TestStyle};
use haratsan_providers::{
    AssistantToolCall, ChatMessage, ChatResult, FunctionCall, MockLlm, Usage,
};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

fn profile(root: &std::path::Path) -> ProjectProfile {
    ProjectProfile {
        root: root.to_path_buf(),
        language: Language::Rust,
        package_name: "demo".into(),
        edition: Some("2021".into()),
        supported: true,
        test_command: "cargo test".into(),
        test_style: TestStyle::InlineCfgTest,
        src_dir: Some(root.join("src")),
        tests_dir: Some(root.join("tests")),
        has_existing_tests: false,
        unit_framework: Some("cargo".into()),
        ui_framework: None,
        ui_ready: false,
        capabilities: Capabilities {
            unit: true,
            integration: true,
            contract: true,
            ui: false,
        },
        notes: vec![],
        android_opt_in: false,
        package_filter: None,
    }
}

fn with_home<T>(f: impl FnOnce() -> T) -> T {
    let home = tempfile::tempdir().unwrap();
    haratsan_core::config::with_haratsan_home(home.path(), f)
}

#[test]
fn agent_loop_ends_on_text_without_tools() {
    with_home(|| {
        let dir = tempfile::tempdir().unwrap();
        let llm = Arc::new(MockLlm::with_complete("готово"));
        let ctx = AgentContext {
            profile: profile(dir.path()),
            config: Config::default(),
            llm: llm.clone(),
            mode: haratsan_core::model::AgentMode::Coding,
            dry_run: true,
            yes: true,
            stream: false,
            cancel: Arc::new(AtomicBool::new(false)),
            steer: Arc::new(std::sync::Mutex::new(std::collections::VecDeque::new())),
            audit: AuditLog::new(),
            permissions: PermissionPolicy::from_config(&Config::default(), true, true, false),
            checkpoints: crate::Checkpoints::disabled(),
            plan: crate::PlanState::new(),
            pending: crate::PendingQueue::new(),
        };
        let registry = ToolRegistry::new(vec![]);
        let mut session = AgentSession::new();
        session.messages.push(ChatMessage::system("sys"));
        session.messages.push(ChatMessage::user("hi"));
        let mut engine = AgentLoop::new(
            &ctx,
            registry,
            AgentOptions {
                deadline_secs: 30,
                stream: false,
                on_delta: None,
                on_activity: None,
            },
        );
        let out = engine.run(&mut session).unwrap();
        assert_eq!(out.final_text, "готово");
        assert!(!out.cancelled);
    });
}

#[test]
fn agent_loop_executes_tool_then_finishes() {
    with_home(|| {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("hello.txt"), "world").unwrap();
        let script = vec![
            ChatResult {
                content: None,
                tool_calls: vec![AssistantToolCall {
                    id: "1".into(),
                    kind: "function".into(),
                    function: FunctionCall {
                        name: "read_file".into(),
                        arguments: r#"{"path":"hello.txt"}"#.into(),
                    },
                }],
                usage: Some(Usage {
                    prompt_tokens: 1,
                    completion_tokens: 1,
                }),
            },
            ChatResult {
                content: Some("прочитал".into()),
                tool_calls: vec![],
                usage: Some(Usage {
                    prompt_tokens: 2,
                    completion_tokens: 2,
                }),
            },
        ];
        let llm = Arc::new(MockLlm::with_chat(script));
        let ctx = AgentContext {
            profile: profile(dir.path()),
            config: Config::default(),
            llm,
            mode: haratsan_core::model::AgentMode::Coding,
            dry_run: true,
            yes: true,
            stream: false,
            cancel: Arc::new(AtomicBool::new(false)),
            steer: Arc::new(std::sync::Mutex::new(std::collections::VecDeque::new())),
            audit: AuditLog::new(),
            permissions: PermissionPolicy::from_config(&Config::default(), true, true, false),
            checkpoints: crate::Checkpoints::disabled(),
            plan: crate::PlanState::new(),
            pending: crate::PendingQueue::new(),
        };
        let registry = crate::tools::default_registry(&ctx);
        let mut session = AgentSession::new();
        session.messages.push(ChatMessage::user("read hello"));
        let mut engine = AgentLoop::new(
            &ctx,
            registry,
            AgentOptions {
                deadline_secs: 30,
                stream: false,
                on_delta: None,
                on_activity: None,
            },
        );
        let out = engine.run(&mut session).unwrap();
        assert_eq!(out.final_text, "прочитал");
        assert_eq!(out.tool_calls, 1);
        assert!(ctx.audit.entries().iter().any(|e| e.tool == "read_file"));
    });
}

#[test]
fn tool_error_becomes_tool_result_not_panic() {
    with_home(|| {
        let dir = tempfile::tempdir().unwrap();
        let script = vec![
            ChatResult {
                content: None,
                tool_calls: vec![AssistantToolCall {
                    id: "1".into(),
                    kind: "function".into(),
                    function: FunctionCall {
                        name: "read_file".into(),
                        arguments: r#"{"path":"../outside.txt"}"#.into(),
                    },
                }],
                usage: None,
            },
            ChatResult {
                content: Some("понял".into()),
                tool_calls: vec![],
                usage: None,
            },
        ];
        let llm = Arc::new(MockLlm::with_chat(script));
        let ctx = AgentContext {
            profile: profile(dir.path()),
            config: Config::default(),
            llm,
            mode: haratsan_core::model::AgentMode::Coding,
            dry_run: true,
            yes: true,
            stream: false,
            cancel: Arc::new(AtomicBool::new(false)),
            steer: Arc::new(std::sync::Mutex::new(std::collections::VecDeque::new())),
            audit: AuditLog::new(),
            permissions: PermissionPolicy::from_config(&Config::default(), true, true, false),
            checkpoints: crate::Checkpoints::disabled(),
            plan: crate::PlanState::new(),
            pending: crate::PendingQueue::new(),
        };
        let registry = crate::tools::default_registry(&ctx);
        let mut session = AgentSession::new();
        session.messages.push(ChatMessage::user("escape"));
        let mut engine = AgentLoop::new(
            &ctx,
            registry,
            AgentOptions {
                deadline_secs: 30,
                stream: false,
                on_delta: None,
                on_activity: None,
            },
        );
        let out = engine.run(&mut session).unwrap();
        assert_eq!(out.final_text, "понял");
        let tool_msg = session.messages.iter().find(|m| m.role == "tool").unwrap();
        let body = tool_msg.content.as_deref().unwrap_or("");
        assert!(
            body.contains("ошибка инструмента")
                || body.contains("tool error")
                || body.contains("выходит за корень")
                || body.contains("outside")
                || body.contains("path"),
            "unexpected tool error text: {body}"
        );
    });
}

#[test]
fn tests_mode_excludes_ssh_git_write() {
    let dir = tempfile::tempdir().unwrap();
    let llm = Arc::new(MockLlm::with_complete("ok"));
    let ctx = AgentContext {
        profile: profile(dir.path()),
        config: Config::default(),
        llm,
        mode: haratsan_core::model::AgentMode::Tests,
        dry_run: true,
        yes: true,
        stream: false,
        cancel: Arc::new(AtomicBool::new(false)),
        steer: Arc::new(std::sync::Mutex::new(std::collections::VecDeque::new())),
        audit: AuditLog::new(),
        permissions: PermissionPolicy::from_config(&Config::default(), true, true, false),
        checkpoints: crate::Checkpoints::disabled(),
        plan: crate::PlanState::new(),
        pending: crate::PendingQueue::new(),
    };
    let registry = crate::tools::default_registry(&ctx);
    let names = registry.names();
    assert!(names.iter().any(|n| n == "write_test"));
    assert!(names.iter().any(|n| n == "run_tests"));
    assert!(names.iter().any(|n| n == "read_file"));
    assert!(names.iter().any(|n| n == "git_status"));
    assert!(!names.iter().any(|n| n == "git_commit"));
    assert!(!names.iter().any(|n| n == "use_ssh"));
    assert!(!names.iter().any(|n| n == "ssh_login"));
}

#[test]
fn coding_mode_includes_git_write() {
    let dir = tempfile::tempdir().unwrap();
    let llm = Arc::new(MockLlm::with_complete("ok"));
    let ctx = AgentContext {
        profile: profile(dir.path()),
        config: Config::default(),
        llm,
        mode: haratsan_core::model::AgentMode::Coding,
        dry_run: true,
        yes: true,
        stream: false,
        cancel: Arc::new(AtomicBool::new(false)),
        steer: Arc::new(std::sync::Mutex::new(std::collections::VecDeque::new())),
        audit: AuditLog::new(),
        permissions: PermissionPolicy::from_config(&Config::default(), true, true, false),
        checkpoints: crate::Checkpoints::disabled(),
        plan: crate::PlanState::new(),
        pending: crate::PendingQueue::new(),
    };
    let registry = crate::tools::default_registry(&ctx);
    let names = registry.names();
    assert!(names.iter().any(|n| n == "git_commit"));
    assert!(names.iter().any(|n| n == "use_ssh"));
}
