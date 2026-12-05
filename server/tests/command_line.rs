use std::path::PathBuf;

use coordinate::launch::command_line::{Command, StartOptions, parse_command};

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

fn home() -> PathBuf {
    PathBuf::from("/home/alex")
}

#[test]
fn running_with_no_words_starts_the_dashboard_on_the_usual_port() {
    let command = parse_command(&words(""), home());

    assert_eq!(
        command,
        Ok(Command::Start(StartOptions {
            port: 7420,
            data_folder: home().join(".coordinate"),
            opens_browser: true,
            is_shared_on_network: false,
            opens_tunnel: false
        }))
    );
}

#[test]
fn a_different_port_can_be_chosen() {
    let command = parse_command(&words("--port 8080"), home());

    assert!(matches!(
        command,
        Ok(Command::Start(StartOptions { port: 8080, .. }))
    ));
}

#[test]
fn the_browser_can_be_left_closed() {
    let command = parse_command(&words("start --no-open"), home());

    assert!(matches!(
        command,
        Ok(Command::Start(StartOptions {
            opens_browser: false,
            ..
        }))
    ));
}

#[test]
fn a_port_that_is_not_a_number_is_refused() {
    let command = parse_command(&words("--port lots"), home());

    assert!(command.is_err());
}

#[test]
fn the_mcp_command_needs_a_key() {
    let command = parse_command(&words("mcp"), home());

    assert!(command.is_err());
}

#[test]
fn the_mcp_command_talks_over_standard_input_with_the_given_key() {
    let command = parse_command(&words("mcp --key abc123"), home());

    assert_eq!(
        command,
        Ok(Command::Mcp {
            key: "abc123".into(),
            data_folder: home().join(".coordinate")
        })
    );
}

#[test]
fn an_unknown_word_is_refused_with_help() {
    let command = parse_command(&words("explode"), home());

    assert!(command.is_err_and(|message| message.contains("coordinate")));
}

#[test]
fn sharing_on_the_home_network_is_off_unless_asked_for() {
    let command = parse_command(&words(""), home());

    assert!(matches!(
        command,
        Ok(Command::Start(StartOptions {
            is_shared_on_network: false,
            ..
        }))
    ));
}

#[test]
fn sharing_on_the_home_network_can_be_turned_on() {
    let command = parse_command(&words("--share"), home());

    assert!(matches!(
        command,
        Ok(Command::Start(StartOptions {
            is_shared_on_network: true,
            ..
        }))
    ));
}

#[test]
fn a_tunnel_for_grok_can_be_asked_for() {
    let command = parse_command(&words("--tunnel"), home());

    assert!(matches!(
        command,
        Ok(Command::Start(StartOptions {
            opens_tunnel: true,
            ..
        }))
    ));
}
