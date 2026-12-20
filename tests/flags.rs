use std::io;
use std::process::{Command, Stdio};

fn ashyo(args: &[&str]) -> (Option<i32>, String, String) {
    let output =
        Command::new(env!("CARGO_BIN_EXE_ashyo")).args(args).env_clear().stdin(Stdio::null()).output().unwrap();
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
    (output.status.code(), text(output.stdout), text(output.stderr))
}

#[test]
fn a_missing_home_fails_with_status_1_when_stderr_is_closed() {
    let (reader, writer) = io::pipe().unwrap();
    drop(reader);
    let mut command = Command::new(env!("CARGO_BIN_EXE_ashyo"));
    command.env_clear().stdin(Stdio::null()).stdout(Stdio::null()).stderr(writer);
    assert_eq!(command.status().unwrap().code(), Some(1));
}

#[test]
fn the_version_prints_the_version_line_the_build_stamped() {
    let version = format!("{}\n", env!("ASHYO_VERSION"));
    assert_eq!(ashyo(&["--version"]), (Some(0), version, String::new()));
}

#[test]
fn the_first_unknown_argument_is_refused() {
    let refused = (Some(2), String::new(), "ashyo: unknown option -h\n".to_owned());
    assert_eq!(ashyo(&["--version", "-h", "-V"]), refused);
}
