use crate::client::Client;
use crate::proto::{PromptReq, ServerEvent};
use anyhow::Result;
use haratsan_agent::ConfirmReply;
use haratsan_core::i18n::{self, Msg};
use haratsan_core::model::AgentMode;
use std::io::{self, Write};
use std::path::Path;

pub fn run_plain(
    client: &Client,
    path: &Path,
    session_id: Option<&str>,
    dry_run: bool,
    mode: Option<AgentMode>,
) -> Result<()> {
    let view = client.open_session(path, session_id)?;
    let sid = view.meta.id.clone();
    eprintln!("{}", i18n::t(Msg::ReplBanner));
    let mut after = view.seq;
    let mut events = client.subscribe(&sid, after)?;
    loop {
        eprint!("{}", i18n::t(Msg::ReplPrompt));
        let _ = io::stderr().flush();
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "/exit" || line == "/quit" {
            break;
        }
        client.prompt(
            &sid,
            &PromptReq {
                prompt: line.to_string(),
                model: None,
                mode,
                plan_mode: false,
                perm_mode: None,
                dry_run,
            },
        )?;
        loop {
            match events.recv() {
                Ok(ServerEvent::Permission { id, ask, .. }) => {
                    eprint!(
                        "{}",
                        i18n::tr(
                            Msg::PermPromptCli,
                            &[("tool", &ask.tool), ("preview", &ask.preview)]
                        )
                    );
                    let _ = io::stderr().flush();
                    let mut ans = String::new();
                    let _ = io::stdin().read_line(&mut ans);
                    let reply = if ans.trim().eq_ignore_ascii_case("y") {
                        ConfirmReply::AllowOnce
                    } else {
                        ConfirmReply::Deny
                    };
                    client.permission(&sid, &id, reply)?;
                }
                Ok(ServerEvent::Askpass { id, prompt, .. }) => {
                    eprint!("{prompt} ");
                    let _ = io::stderr().flush();
                    let mut ans = String::new();
                    let _ = io::stdin().read_line(&mut ans);
                    client.askpass(&id, Some(ans.trim().to_string()))?;
                }
                Ok(ServerEvent::Outcome { seq, outcome, .. }) => {
                    println!("{}", outcome.final_text);
                    after = seq;
                    events = client.subscribe(&sid, after)?;
                    break;
                }
                Ok(ServerEvent::Error { seq, error, .. }) => {
                    eprintln!("{}{error}", i18n::t(Msg::ErrorPrefix));
                    after = seq;
                    events = client.subscribe(&sid, after)?;
                    break;
                }
                Ok(_) => {}
                Err(_) => return Ok(()),
            }
        }
    }
    Ok(())
}
