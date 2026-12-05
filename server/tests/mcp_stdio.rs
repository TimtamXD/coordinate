use coordinate::household::Household;
use coordinate::mcp::stdio::serve_stdio;
use coordinate::members::model::HomeSetup;
use coordinate::platform::clock::FixedClock;
use coordinate::platform::database::Database;
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, Lines, duplex};

const INITIALIZE: &str =
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"clientInfo":{"name":"Claude"}}}"#;
const LIST_PEOPLE: &str = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_people","arguments":{}}}"#;
const PIPE_SIZE: usize = 64 * 1024;

struct DesktopAgent {
    typing: DuplexStream,
    reading: Lines<BufReader<DuplexStream>>,
}

impl DesktopAgent {
    fn connect(household: &Household, key: &str) -> DesktopAgent {
        let (typing, agent_input) = duplex(PIPE_SIZE);
        let (agent_output, reading) = duplex(PIPE_SIZE);
        let household = household.clone();
        let key = key.to_string();
        tokio::spawn(async move {
            serve_stdio(&household, &key, BufReader::new(agent_input), agent_output).await
        });
        DesktopAgent {
            typing,
            reading: BufReader::new(reading).lines(),
        }
    }

    async fn ask(&mut self, request: &str) -> Value {
        self.typing
            .write_all(format!("{request}\n").as_bytes())
            .await
            .expect("sent");
        let line = self
            .reading
            .next_line()
            .await
            .expect("read")
            .expect("a reply");
        serde_json::from_str(&line).expect("json reply")
    }
}

async fn home_with_alex() -> (Household, String) {
    let household = Household::new(
        Database::in_memory().await.expect("database"),
        FixedClock::at(Default::default()),
    );
    let invitation = household
        .set_up_home(HomeSetup {
            home_name: "Our place".into(),
            your_name: "Alex".into(),
        })
        .await
        .expect("setup");
    (household, invitation.key)
}

#[tokio::test]
async fn a_desktop_agent_can_list_the_people_in_the_home() {
    let (household, key) = home_with_alex().await;
    let mut agent = DesktopAgent::connect(&household, &key);
    agent.ask(INITIALIZE).await;

    let people = agent.ask(LIST_PEOPLE).await;

    assert!(
        people["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("Alex")
    );
}

#[tokio::test]
async fn a_desktop_agent_stops_working_as_soon_as_its_key_is_replaced() {
    let (household, key) = home_with_alex().await;
    let mut agent = DesktopAgent::connect(&household, &key);
    agent.ask(INITIALIZE).await;
    let alex = household.members().await.expect("members").remove(0);
    household.replace_key(&alex).await.expect("new key");

    let people = agent.ask(LIST_PEOPLE).await;

    assert_eq!(people["result"]["isError"], Value::Bool(true));
}
