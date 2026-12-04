use std::io::{BufRead, Cursor, Read};

use coordinate::household::Household;
use coordinate::mcp::stdio::serve_stdio;
use coordinate::members::model::HomeSetup;
use coordinate::platform::clock::FixedClock;
use coordinate::platform::database::Database;
use serde_json::Value;

const INITIALIZE: &str =
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"clientInfo":{"name":"Claude"}}}"#;
const LIST_PEOPLE: &str = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_people","arguments":{}}}"#;

struct KeyReplacedAfterFirstLine {
    lines: Cursor<Vec<u8>>,
    household: Household,
    has_replaced: bool,
}

impl Read for KeyReplacedAfterFirstLine {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.lines.read(buffer)
    }
}

impl BufRead for KeyReplacedAfterFirstLine {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        if !self.has_replaced && self.lines.position() > 0 {
            let alex = self.household.members().expect("members").remove(0);
            self.household.replace_key(&alex).expect("new key");
            self.has_replaced = true;
        }
        self.lines.fill_buf()
    }

    fn consume(&mut self, amount: usize) {
        self.lines.consume(amount)
    }
}

fn home_with_alex() -> (Household, String) {
    let household = Household::new(
        Database::in_memory().expect("database"),
        FixedClock::at(Default::default()),
    );
    let invitation = household
        .set_up_home(HomeSetup {
            home_name: "Our place".into(),
            your_name: "Alex".into(),
        })
        .expect("setup");
    (household, invitation.key)
}

fn replies(output: &[u8]) -> Vec<Value> {
    String::from_utf8_lossy(output)
        .lines()
        .map(|line| serde_json::from_str(line).expect("json reply"))
        .collect()
}

#[test]
fn a_desktop_agent_can_list_the_people_in_the_home() {
    let (household, key) = home_with_alex();
    let input = Cursor::new(format!("{INITIALIZE}\n{LIST_PEOPLE}\n").into_bytes());
    let mut output = Vec::new();

    serve_stdio(&household, &key, input, &mut output).expect("served");

    assert!(
        replies(&output)[1]["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("Alex")
    );
}

#[test]
fn a_desktop_agent_stops_working_as_soon_as_its_key_is_replaced() {
    let (household, key) = home_with_alex();
    let input = KeyReplacedAfterFirstLine {
        lines: Cursor::new(format!("{INITIALIZE}\n{LIST_PEOPLE}\n").into_bytes()),
        household: household.clone(),
        has_replaced: false,
    };
    let mut output = Vec::new();

    serve_stdio(&household, &key, input, &mut output).expect("served");

    assert_eq!(replies(&output)[1]["result"]["isError"], Value::Bool(true));
}
