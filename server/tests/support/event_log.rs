use super::*;

pub async fn app_and_database() -> (Router, Database) {
    let database = Database::in_memory().await.expect("in-memory database");
    let app = build_app(database.clone(), FixedClock::at(moment(SATURDAY_MORNING))).await;
    (app, database)
}

pub async fn everything_in_the_event_log(database: &Database) -> String {
    let connection = database.lock().await;
    let mut rows = connection
        .query("SELECT * FROM event_log", ())
        .await
        .expect("event log rows");
    let mut stored = String::new();
    while let Some(row) = rows.next().await.expect("next row") {
        for column in 0..row.column_count() {
            stored.push_str(&format!("{:?} ", row.get_value(column).expect("value")));
        }
        stored.push('\n');
    }
    stored
}

pub fn logged_tool_calls(log: &Value) -> Vec<Value> {
    log.as_array()
        .expect("event log list")
        .iter()
        .filter(|event| event["kind"] == json!("tool_call"))
        .cloned()
        .collect()
}

pub fn logged_names(log: &Value) -> Vec<String> {
    log.as_array()
        .expect("event log list")
        .iter()
        .map(|event| event["name"].as_str().unwrap_or_default().to_string())
        .collect()
}
