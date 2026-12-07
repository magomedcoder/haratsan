pub mod job;
pub mod picker;
pub mod session;
pub mod slash_table;

use picker::PickerScreen;
use session::SessionScreen;

pub enum Screen {
    Picker(PickerScreen),
    Session(Box<SessionScreen>),
}
