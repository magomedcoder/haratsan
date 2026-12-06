use std::sync::Mutex;

static LAST: Mutex<Option<String>> = Mutex::new(None);

pub fn install() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info.to_string();
        if let Ok(mut g) = LAST.lock() {
            *g = Some(msg);
        }
        prev(info);
    }));
}

pub fn take_last_panic_detail() -> Option<String> {
    LAST.lock().ok().and_then(|mut g| g.take())
}
