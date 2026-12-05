use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::Value;

const INITIALIZE: &str =
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"clientInfo":{"name":"Claude"}}}"#;

fn desktop_app_reads_from_coordinate_mcp(data_folder: &std::path::Path) -> String {
    let mut coordinate = Command::new(env!("CARGO_BIN_EXE_coordinate"))
        .args(["mcp", "--key", "a-key-that-does-not-exist", "--data"])
        .arg(data_folder)
        .env_remove("TURSO_DATABASE_URL")
        .env_remove("TURSO_AUTH_TOKEN")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("coordinate starts");
    writeln!(coordinate.stdin.take().expect("input"), "{INITIALIZE}").expect("send");
    let output = coordinate.wait_with_output().expect("coordinate finishes");
    String::from_utf8(output.stdout).expect("text output")
}

#[test]
fn a_desktop_app_only_ever_reads_mcp_replies_never_log_lines() {
    let data_folder = tempfile::tempdir().expect("temporary folder");

    let output = desktop_app_reads_from_coordinate_mcp(data_folder.path());

    let lines_that_are_not_mcp: Vec<&str> = output
        .lines()
        .filter(|line| {
            serde_json::from_str::<Value>(line)
                .map(|reply| reply["jsonrpc"] != "2.0")
                .unwrap_or(true)
        })
        .collect();
    assert_eq!(
        lines_that_are_not_mcp,
        Vec::<&str>::new(),
        "output: {output}"
    );
}
