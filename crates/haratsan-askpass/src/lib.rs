use std::ffi::OsString;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, ExitCode};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};

pub const HARATSAN_ASKPASS: &str = "HARATSAN_ASKPASS";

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

    let env = vec![
        ("GIT_ASKPASS", exe.clone().into_os_string()),
        ("SSH_ASKPASS", exe.clone().into_os_string()),
        ("SSH_ASKPASS_REQUIRE", OsString::from("force")),
        (
            HARATSAN_ASKPASS,
            OsString::from(format!("{address} {token}")),
        ),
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
    let target = std::env::var(HARATSAN_ASKPASS).ok()?;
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
