pub mod job;
pub mod language;
pub mod picker;
pub mod session;
pub mod slash_table;

use language::LanguageScreen;
use picker::PickerScreen;
use session::SessionScreen;

pub enum Screen {
    Language(LanguageScreen),
    Picker(PickerScreen),
    Session(Box<SessionScreen>),
}
