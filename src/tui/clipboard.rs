use std::io::{self, ErrorKind, Read};
use std::os::unix::process::CommandExt;
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use base64::Engine;
use base64::alphabet::STANDARD;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use rustix::process::{Pid, Signal, kill_process_group};

fn tools() -> Vec<&'static [&'static str]> {
    let mut tools: Vec<&'static [&'static str]> = Vec::new();
    if cfg!(target_os = "macos") {
        tools.push(&["pbpaste"]);
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        tools.push(&["wl-paste", "--no-newline"]);
    }
    tools.push(&["xclip", "-out", "-selection", "clipboard"]);
    tools.push(&["xsel", "--output", "--clipboard"]);
    tools.push(&["termux-clipboard-get"]);
    tools
}

const LIMIT: Duration = Duration::from_secs(2);

pub fn read_tool() -> Result<String, String> {
    read_within(&tools(), LIMIT)
}

pub fn read_within(tools: &[&[&str]], limit: Duration) -> Result<String, String> {
    for tool in tools {
        match run(tool, limit) {
            Ok(Some(output)) if output.status.success() => {
                return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
            }
            Ok(Some(output)) => return Err(String::from_utf8_lossy(&output.stderr).into_owned()),
            Ok(None) => {
                return Err(format!(
                    "{} gave no clipboard within {} seconds and was stopped.",
                    tool[0],
                    limit.as_secs()
                ));
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    Err("No clipboard tool is installed.".to_owned())
}

fn drained(pipe: Option<impl Read>) -> Vec<u8> {
    let mut read = Vec::new();
    if let Some(mut pipe) = pipe {
        let _ = pipe.read_to_end(&mut read);
    }
    read
}

fn run(tool: &[&str], limit: Duration) -> io::Result<Option<Output>> {
    let mut child = Command::new(tool[0])
        .args(&tool[1..])
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let (stdout, stderr) = (child.stdout.take(), child.stderr.take());
    let errors = thread::Builder::new().name("clipboard-err".to_owned()).spawn(move || drained(stderr))?;
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new().name("clipboard-read".to_owned()).spawn(move || {
        let read = drained(stdout);
        let _ = sender.send((read, errors.join().unwrap_or_default()));
    })?;
    let Ok((stdout, stderr)) = receiver.recv_timeout(limit) else {
        let _ = kill_process_group(Pid::from_child(&child), Signal::KILL);
        child.wait()?;
        return Ok(None);
    };
    Ok(Some(Output { status: child.wait()?, stdout, stderr }))
}

const BASE64: GeneralPurpose = GeneralPurpose::new(
    &STANDARD,
    GeneralPurposeConfig::new()
        .with_decode_allow_trailing_bits(true)
        .with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

pub fn copy(text: &str) -> String {
    format!("\x1b]52;c;{}\x07", BASE64.encode(text))
}

pub const QUERY: &str = "\x1b]52;c;?\x07";

pub fn answer(reply: &str) -> Option<String> {
    let (_, data) = reply.strip_prefix("52;")?.split_once(';')?;
    String::from_utf8(BASE64.decode(data).ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clipboard_tool_still_running_at_the_limit_is_stopped_and_named() {
        let stopped = "cat gave no clipboard within 0 seconds and was stopped.".to_owned();
        assert_eq!(read_within(&[&["cat"]], Duration::ZERO), Err(stopped));
    }

    #[test]
    fn a_clipboard_tool_filling_its_error_pipe_is_heard_out_in_full() {
        let flooding: &[&str] = &["sh", "-c", "head -c 70000 /dev/zero >&2; exit 1"];
        assert_eq!(read_within(&[flooding], LIMIT).map_err(|error| error.len()), Err(70000));
    }

    #[test]
    fn a_clipboard_tool_runs_in_a_process_group_of_its_own_so_its_helpers_are_stopped_with_it() {
        let own = r#"read -r pid _ _ _ group _ < /proc/$$/stat; [ "$pid" = "$group" ] && printf own"#;
        assert_eq!(read_within(&[&["sh", "-c", own]], LIMIT), Ok("own".to_owned()));
    }

    #[test]
    fn a_missing_clipboard_tool_gives_way_to_the_next() {
        assert_eq!(read_within(&[&["ashyo-no-such-tool"], &["printf", "pasted"]], LIMIT), Ok("pasted".to_owned()));
    }
}
