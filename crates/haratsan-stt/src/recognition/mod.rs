use std::os::raw::c_int;

mod sequential;

pub(crate) use sequential::Recognizer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DecodingState {
    Finalized,
    Running,
    Failed,
}

impl DecodingState {
    pub(crate) fn from_c_int(value: c_int) -> Self {
        match value {
            1 => Self::Finalized,
            0 => Self::Running,
            _ => Self::Failed,
        }
    }
}
