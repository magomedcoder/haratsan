use super::OverlayAction;
use crate::popup::{Popup, PopupItem, draw_popup};
use crate::theme::Theme;
use crossterm::event::{KeyCode, KeyEvent};
use haratsan_core::i18n::{self, Msg};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::Clear;

#[derive(Debug, Clone)]
pub struct DeviceChoice {
    pub name: String,
}

#[derive(Debug)]
pub struct DevicesOverlay {
    pub items: Vec<DeviceChoice>,
    pub selected: usize,
    current_input: String,
}

impl DevicesOverlay {
    pub fn open() -> Self {
        let current_input = haratsan_mic::load_input_device();
        let mut items = vec![DeviceChoice {
            name: String::new(),
        }];
        if let Ok(devs) = haratsan_stt::list_input_devices() {
            for name in devs {
                items.push(DeviceChoice { name });
            }
        }
        let selected = items
            .iter()
            .position(|item| item.name == current_input)
            .unwrap_or(0);
        Self {
            items,
            selected,
            current_input,
        }
    }

    pub fn refresh_current(&mut self) {
        self.current_input = haratsan_mic::load_input_device();
    }

    pub fn draw(&self, frame: &mut Frame<'_>, area: Rect, theme: &Theme) {
        frame.render_widget(Clear, area);
        let items: Vec<PopupItem> = self
            .items
            .iter()
            .map(|item| {
                let label = if item.name.is_empty() {
                    i18n::t(Msg::MicDeviceDefault).to_string()
                } else {
                    item.name.clone()
                };
                let desc = if item.name == self.current_input {
                    i18n::t(Msg::MicDeviceCurrent).to_string()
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
                title: i18n::t(Msg::MicDevicesTitle),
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
                    OverlayAction::SelectMicDevice {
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
