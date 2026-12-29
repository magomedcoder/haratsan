use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use haratsan_core::config::Config;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    CommandPalette,
    HistoryPrev,
    HistoryNext,
    HistorySearch,
    ProjectPicker,
    NewTab,
    ExternalEditor,
    AllowTool,
    DenyTool,
    ExpandFold,
}

impl Action {
    pub fn id(self) -> &'static str {
        match self {
            Self::CommandPalette => "command_palette",
            Self::HistoryPrev => "history_prev",
            Self::HistoryNext => "history_next",
            Self::HistorySearch => "history_search",
            Self::ProjectPicker => "project_picker",
            Self::NewTab => "new_tab",
            Self::ExternalEditor => "external_editor",
            Self::AllowTool => "allow_tool",
            Self::DenyTool => "deny_tool",
            Self::ExpandFold => "expand_fold",
        }
    }

    pub fn all() -> &'static [Action] {
        &[
            Self::CommandPalette,
            Self::HistoryPrev,
            Self::HistoryNext,
            Self::HistorySearch,
            Self::ProjectPicker,
            Self::NewTab,
            Self::ExternalEditor,
            Self::AllowTool,
            Self::DenyTool,
            Self::ExpandFold,
        ]
    }
}

#[derive(Debug, Clone)]
pub struct Keybinds {
    map: HashMap<Action, KeyChord>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyChord {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

impl Keybinds {
    pub fn load() -> Self {
        let mut binds = Self::defaults();
        if let Ok(cfg) = Config::load() {
            for action in Action::all() {
                if let Some(raw) = cfg.keybinds.get(action.id())
                    && let Some(chord) = parse_chord(raw)
                {
                    binds.map.insert(*action, chord);
                }
            }
        }
        binds
    }

    pub fn defaults() -> Self {
        let mut map = HashMap::new();
        map.insert(
            Action::CommandPalette,
            KeyChord {
                code: KeyCode::Char('p'),
                modifiers: KeyModifiers::CONTROL,
            },
        );
        map.insert(
            Action::HistoryPrev,
            KeyChord {
                code: KeyCode::Char('n'),
                modifiers: KeyModifiers::CONTROL,
            },
        );
        map.insert(
            Action::HistoryNext,
            KeyChord {
                code: KeyCode::Up,
                modifiers: KeyModifiers::NONE,
            },
        );
        map.insert(
            Action::HistorySearch,
            KeyChord {
                code: KeyCode::Char('r'),
                modifiers: KeyModifiers::CONTROL,
            },
        );
        map.insert(
            Action::ProjectPicker,
            KeyChord {
                code: KeyCode::Char('o'),
                modifiers: KeyModifiers::CONTROL,
            },
        );
        map.insert(
            Action::NewTab,
            KeyChord {
                code: KeyCode::Char('t'),
                modifiers: KeyModifiers::CONTROL,
            },
        );
        map.insert(
            Action::AllowTool,
            KeyChord {
                code: KeyCode::Char('y'),
                modifiers: KeyModifiers::NONE,
            },
        );
        map.insert(
            Action::DenyTool,
            KeyChord {
                code: KeyCode::Char('n'),
                modifiers: KeyModifiers::NONE,
            },
        );
        map.insert(
            Action::ExpandFold,
            KeyChord {
                code: KeyCode::Char('g'),
                modifiers: KeyModifiers::CONTROL,
            },
        );
        Self { map }
    }

    pub fn matches(&self, action: Action, key: KeyEvent) -> bool {
        self.map.get(&action).is_some_and(|chord| {
            chord.code == normalize_code(key.code)
                && modifiers_match(chord.modifiers, key.modifiers)
        })
    }

    pub fn label(&self, action: Action) -> String {
        self.map
            .get(&action)
            .map(format_chord)
            .unwrap_or_else(|| action.id().to_string())
    }

    pub fn entries(&self) -> Vec<(String, String)> {
        Action::all()
            .iter()
            .map(|a| (self.label(*a), a.id().to_string()))
            .collect()
    }
}

fn normalize_code(code: KeyCode) -> KeyCode {
    match code {
        KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
        other => other,
    }
}

fn modifiers_match(want: KeyModifiers, got: KeyModifiers) -> bool {
    let strip =
        |m: KeyModifiers| m & (KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT);
    strip(want) == strip(got)
}

pub fn parse_chord(raw: &str) -> Option<KeyChord> {
    let mut modifiers = KeyModifiers::NONE;
    let mut key = None;
    for part in raw.split('+') {
        let p = part.trim().to_ascii_lowercase();
        match p.as_str() {
            "ctrl" | "control" => modifiers |= KeyModifiers::CONTROL,
            "alt" => modifiers |= KeyModifiers::ALT,
            "shift" => modifiers |= KeyModifiers::SHIFT,
            "up" => key = Some(KeyCode::Up),
            "down" => key = Some(KeyCode::Down),
            "enter" => key = Some(KeyCode::Enter),
            "esc" | "escape" => key = Some(KeyCode::Esc),
            "tab" => key = Some(KeyCode::Tab),
            other if other.len() == 1 => key = Some(KeyCode::Char(other.chars().next()?)),
            _ => return None,
        }
    }
    Some(KeyChord {
        code: key?,
        modifiers,
    })
}

fn format_chord(chord: &KeyChord) -> String {
    let mut parts = Vec::new();
    if chord.modifiers.contains(KeyModifiers::CONTROL) {
        parts.push("Ctrl".to_string());
    }
    if chord.modifiers.contains(KeyModifiers::ALT) {
        parts.push("Alt".to_string());
    }
    if chord.modifiers.contains(KeyModifiers::SHIFT) {
        parts.push("Shift".to_string());
    }
    parts.push(match chord.code {
        KeyCode::Char(c) => c.to_ascii_uppercase().to_string(),
        KeyCode::Up => "Up".into(),
        KeyCode::Down => "Down".into(),
        KeyCode::Enter => "Enter".into(),
        KeyCode::Esc => "Esc".into(),
        KeyCode::Tab => "Tab".into(),
        other => format!("{other:?}"),
    });
    parts.join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ctrl_p() {
        let c = parse_chord("ctrl+p").unwrap();
        assert_eq!(c.code, KeyCode::Char('p'));
        assert!(c.modifiers.contains(KeyModifiers::CONTROL));
    }
}
