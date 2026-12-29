mod branch;
mod chat_sessions;
mod checkpoints;
mod devices;
mod diff;
mod manual;
mod model;
mod palette;
mod plan;
mod security;
mod session_list;
mod tests;
mod wiki;

pub use branch::BranchOverlay;
pub use chat_sessions::ChatSessionsOverlay;
pub use checkpoints::CheckpointOverlay;
pub use devices::DevicesOverlay;
pub use diff::DiffOverlay;
pub use manual::ManualOverlay;
pub use model::ModelOverlay;
pub use palette::PaletteOverlay;
pub use plan::{PlanDecision, PlanOverlay};
pub use security::SecurityOverlay;
pub use session_list::SessionListOverlay;
pub use tests::TestsOverlay;
pub use wiki::WikiOverlay;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::theme::Theme;

#[derive(Debug)]
pub enum Overlay {
    Manual(ManualOverlay),
    Recent(SessionListOverlay),
    ChatSessions(ChatSessionsOverlay),
    Diff(DiffOverlay),
    Branch(BranchOverlay),
    Plan(PlanOverlay),
    Security(SecurityOverlay),
    Model(ModelOverlay),
    Tests(TestsOverlay),
    Wiki(WikiOverlay),
    Devices(DevicesOverlay),
    Palette(PaletteOverlay),
    Checkpoints(CheckpointOverlay),
}

#[derive(Debug, Clone)]
pub enum OverlayAction {
    None,
    Close,
    SwitchSession(std::path::PathBuf),
    ResumeChatSession(String),
    NewChatSession,
    SwitchBranch(String),
    SelectModel(String),
    PlanDone(PlanDecision),
    TestsRunAgent(String),
    SecurityStatus(String),
    WikiAnalyze,
    WikiPlan,
    WikiHelp,
    SelectVoiceDevice { input: bool, name: String },
    RunSlash(String),
    RunKeybind(String),
    RestoreCheckpoint(u64),
    WikiDrift,
    WikiUpdate,
}

impl Overlay {
    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        match self {
            Overlay::Manual(o) => o.draw(frame, area, theme),
            Overlay::Recent(o) => o.draw(frame, area, theme),
            Overlay::ChatSessions(o) => o.draw(frame, area, theme),
            Overlay::Diff(o) => o.draw(frame, area, theme),
            Overlay::Branch(o) => o.draw(frame, area, theme),
            Overlay::Plan(o) => o.draw(frame, area, theme),
            Overlay::Security(o) => o.draw(frame, area, theme),
            Overlay::Model(o) => o.draw(frame, area, theme),
            Overlay::Tests(o) => o.draw(frame, area, theme),
            Overlay::Wiki(o) => o.draw(frame, area, theme),
            Overlay::Devices(o) => o.draw(frame, area, theme),
            Overlay::Palette(o) => o.draw(frame, area, theme),
            Overlay::Checkpoints(o) => o.draw(frame, area, theme),
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> OverlayAction {
        match self {
            Overlay::Manual(o) => o.handle_key(key),
            Overlay::Recent(o) => o.handle_key(key),
            Overlay::ChatSessions(o) => o.handle_key(key),
            Overlay::Diff(o) => o.handle_key(key),
            Overlay::Branch(o) => o.handle_key(key),
            Overlay::Plan(o) => o.handle_key(key),
            Overlay::Security(o) => o.handle_key(key),
            Overlay::Model(o) => o.handle_key(key),
            Overlay::Tests(o) => o.handle_key(key),
            Overlay::Wiki(o) => o.handle_key(key),
            Overlay::Devices(o) => o.handle_key(key),
            Overlay::Palette(o) => o.handle_key(key),
            Overlay::Checkpoints(o) => o.handle_key(key),
        }
    }

    pub fn scroll_content(&mut self, up: bool) -> bool {
        let code = if up {
            KeyCode::PageUp
        } else {
            KeyCode::PageDown
        };
        match self {
            Overlay::Manual(_)
            | Overlay::Diff(_)
            | Overlay::Plan(_)
            | Overlay::Security(_)
            | Overlay::Tests(_)
            | Overlay::Wiki(_)
            | Overlay::Checkpoints(_) => {
                let _ = self.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
                true
            }
            _ => false,
        }
    }
}
