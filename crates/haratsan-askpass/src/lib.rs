use std::ffi::OsString;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};

static COMMAND_ENV: OnceLock<Vec<(&'static str, OsString)>> = OnceLock::new();

pub struct AskpassRequest {
    pub prompt: String,
    reply: Sender<Option<String>>,
}

impl AskpassRequest {
    pub fn answer(self, answer: Option<String>) {
        let _ = self.reply.send(answer);
    }
}

pub fn start() -> Option<Receiver<AskpassRequest>> {
    let exe = std::env::current_exe().ok()?;
    let listener = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let address = listener.local_addr().ok()?;
    let token = format!("{:x}", unix_nonce());

    let dir = std::env::temp_dir().join(format!(
        "haratsan-askpass-{}-{}",
        std::process::id(),
        unix_nonce()
    ));
    std::fs::create_dir_all(&dir).ok()?;
    std::fs::write(dir.join("endpoint"), format!("{address} {token}\n")).ok()?;
    let helper = place_helper(&dir, &exe).ok()?;

    let env = vec![
        ("GIT_ASKPASS", helper.clone().into_os_string()),
        ("SSH_ASKPASS", helper.into_os_string()),
        ("SSH_ASKPASS_REQUIRE", OsString::from("force")),
        ("DISPLAY", OsString::from(":0")),
    ];
    if COMMAND_ENV.set(env).is_err() {
        return None;
    }

    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let sender = sender.clone();
            let token = token.clone();
            std::thread::spawn(move || serve(stream, &token, &sender));
        }
    });
    Some(receiver)
}

fn serve(mut stream: TcpStream, token: &str, sender: &Sender<AskpassRequest>) {
    let mut request = String::new();
    if stream.read_to_string(&mut request).is_err() {
        return;
    }
    let Some((sent_token, prompt)) = request.split_once('\n') else {
        return;
    };
    if sent_token != token {
        return;
    }
    let (reply, answer) = channel();
    if sender
        .send(AskpassRequest {
            prompt: prompt.to_string(),
            reply,
        })
        .is_err()
    {
        return;
    }
    let response = match answer.recv() {
        Ok(Some(answer)) => format!("1\n{answer}"),
        _ => "0".to_string(),
    };
    let _ = stream.write_all(response.as_bytes());
}

pub fn apply(command: &mut Command) -> &mut Command {
    if let Some(env) = COMMAND_ENV.get() {
        command.envs(env.iter().map(|(key, value)| (*key, value)));
    }
    command
}

pub fn run_helper() -> Option<ExitCode> {
    let target = askpass_target()?;
    let mut args = std::env::args_os().skip(1);
    let (Some(prompt), None) = (args.next(), args.next()) else {
        return None;
    };
    if std::io::IsTerminal::is_terminal(&std::io::stdout()) {
        return None;
    }
    let (address, token) = target.split_once(' ')?;
    let answer = ask(address, token, &prompt.to_string_lossy());
    Some(match answer {
        Some(answer) => {
            println!("{answer}");
            ExitCode::SUCCESS
        }
        None => ExitCode::FAILURE,
    })
}

fn askpass_target() -> Option<String> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(target) = read_endpoint(exe.parent())
    {
        return Some(target);
    }
    for key in ["GIT_ASKPASS", "SSH_ASKPASS"] {
        let Ok(raw) = std::env::var(key) else {
            continue;
        };
        if let Some(target) = read_endpoint(Path::new(&raw).parent()) {
            return Some(target);
        }
    }
    None
}

fn read_endpoint(dir: Option<&Path>) -> Option<String> {
    let text = std::fs::read_to_string(dir?.join("endpoint")).ok()?;
    let text = text.trim().to_string();
    if text.is_empty() { None } else { Some(text) }
}

fn place_helper(dir: &Path, exe: &Path) -> std::io::Result<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let launcher = dir.join("askpass");
        let body = format!("#!/bin/sh\nexec {} \"$@\"\n", shell_single_quote(exe));
        std::fs::write(&launcher, body)?;
        let mut perms = std::fs::metadata(&launcher)?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&launcher, perms)?;
        Ok(launcher)
    }
    #[cfg(windows)]
    {
        let name = exe
            .file_name()
            .unwrap_or_else(|| std::ffi::OsStr::new("haratsan.exe"));
        let dest = dir.join(name);
        if std::fs::hard_link(exe, &dest).is_err() {
            std::fs::copy(exe, &dest)?;
        }
        Ok(dest)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (dir, exe);
        Err(std::io::Error::other("askpass helper is unsupported"))
    }
}

#[cfg(unix)]
fn shell_single_quote(path: &Path) -> String {
    format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
}

fn ask(address: &str, token: &str, prompt: &str) -> Option<String> {
    let mut stream = TcpStream::connect(address).ok()?;
    stream
        .write_all(format!("{token}\n{prompt}").as_bytes())
        .ok()?;
    stream.shutdown(std::net::Shutdown::Write).ok()?;
    let mut response = String::new();
    stream.read_to_string(&mut response).ok()?;
    response.strip_prefix("1\n").map(str::to_string)
}

pub fn is_secret(prompt: &str) -> bool {
    let prompt = prompt.to_lowercase();
    !(prompt.starts_with("username") || prompt.contains("yes/no"))
}

fn unix_nonce() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
        ^ (std::process::id() as u64)
}
