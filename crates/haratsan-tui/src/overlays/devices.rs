use super::OverlayAction;
use crate::popup::{Popup, PopupItem, draw_popup};
use crate::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent};
use haratsan_core::i18n::{self, Msg};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::Clear;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind {
    Input,
    Output,
}

#[derive(Debug, Clone)]
pub struct DeviceChoice {
    pub kind: DeviceKind,
    pub name: String,
}

#[derive(Debug)]
pub struct DevicesOverlay {
    pub items: Vec<DeviceChoice>,
    pub selected: usize,
    current_input: String,
    current_output: String,
}

impl DevicesOverlay {
    pub fn open() -> Self {
        let current_input = haratsan_voice::load_input_device();
        let current_output = haratsan_voice::load_output_device();
        let mut items = vec![DeviceChoice {
            kind: DeviceKind::Input,
            name: String::new(),
        }];
        if let Ok(devs) = haratsan_stt::list_input_devices() {
            for name in devs {
                items.push(DeviceChoice {
                    kind: DeviceKind::Input,
                    name,
                });
            }
        }
        items.push(DeviceChoice {
            kind: DeviceKind::Output,
            name: String::new(),
        });
        if let Ok(devs) = haratsan_tts::list_output_devices() {
            for name in devs {
                items.push(DeviceChoice {
                    kind: DeviceKind::Output,
                    name,
                });
            }
        }
        let selected = items
            .iter()
            .position(|item| match item.kind {
                DeviceKind::Input => item.name == current_input,
                DeviceKind::Output => false,
            })
            .unwrap_or(0);
        Self {
            items,
            selected,
            current_input,
            current_output,
        }
    }

    pub fn refresh_current(&mut self) {
        self.current_input = haratsan_voice::load_input_device();
        self.current_output = haratsan_voice::load_output_device();
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        frame.render_widget(Clear, area);
        let items: Vec<PopupItem> = self
            .items
            .iter()
            .map(|item| {
                let kind = match item.kind {
                    DeviceKind::Input => i18n::t(Msg::VoiceDeviceIn),
                    DeviceKind::Output => i18n::t(Msg::VoiceDeviceOut),
                };
                let label = if item.name.is_empty() {
                    format!("{kind}: {}", i18n::t(Msg::VoiceDeviceDefault))
                } else {
                    format!("{kind}: {}", item.name)
                };
                let current = match item.kind {
                    DeviceKind::Input => item.name == self.current_input,
                    DeviceKind::Output => item.name == self.current_output,
                };
                let desc = if current {
                    i18n::t(Msg::VoiceDeviceCurrent).to_string()
                } else {
                    String::new()
                };
                PopupItem::new(label, desc)
            })
            .collect();
        draw_popup(
            frame,
            area,
            theme,
            &Popup {
                title: i18n::t(Msg::VoiceDevicesTitle),
                items: &items,
                selected: self.selected.min(items.len().saturating_sub(1)),
                show_descriptions: true,
            },
        );
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> OverlayAction {
        match key.code {
            KeyCode::Esc => OverlayAction::Close,
            KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                OverlayAction::None
            }
            KeyCode::Down => {
                if !self.items.is_empty() {
                    self.selected = (self.selected + 1).min(self.items.len() - 1);
                }
                OverlayAction::None
            }
            KeyCode::Enter => {
                if let Some(item) = self.items.get(self.selected) {
                    OverlayAction::SelectVoiceDevice {
                        input: item.kind == DeviceKind::Input,
                        name: item.name.clone(),
                    }
                } else {
                    OverlayAction::Close
                }
            }
            _ => OverlayAction::None,
        }
    }
}
