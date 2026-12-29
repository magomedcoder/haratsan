use crate::sys::vosk_set_log_level;

pub(crate) fn silence_native_log() {
    unsafe { vosk_set_log_level(-2) }
}
