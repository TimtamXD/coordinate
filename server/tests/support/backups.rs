use super::*;

pub const BACKUP: &str = "/api/backup";
pub const BACKUP_STATUS: &str = "/api/backup/status";
pub const RESTORE_PREVIEW: &str = "/api/backup/restore/preview";
pub const RESTORE: &str = "/api/backup/restore";

pub fn spreadsheet(list: &str) -> String {
    format!("/api/backup/spreadsheet/{list}")
}

pub struct FilledHome {
    pub home: TestHome,
}

impl FilledHome {
    pub async fn set_up() -> FilledHome {
        let home = TestHome::set_up().await;
        let filled = FilledHome { home };
        filled
            .alex_sends(
                "POST",
                "/api/chores",
                Some(json!({"title": "Take the bins out", "assignee_id": filled.home.alex_id, "cadence": "weekly", "minutes": 10, "starts_at": "2026-12-07T19:00:00"})),
            )
            .await;
        filled
            .alex_sends(
                "POST",
                "/api/items",
                Some(json!({"name": "Milk", "place": "fridge", "quantity": 2, "unit": "L"})),
            )
            .await;
        filled
            .alex_sends("POST", "/api/shopping", Some(json!({"name": "Bread"})))
            .await;
        filled
            .home
            .alex_agent_uses(
                "post_conversation_note",
                json!({"transcript": "Sam: can you do the bins Monday? Alex: sure", "summary": "Alex does the bins"}),
            )
            .await;
        filled
    }

    pub async fn alex_sends(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        self.home
            .alex
            .in_household(&self.home.household_id, method, path, body)
            .await
    }

    pub async fn alex_downloads_backup(&self) -> Value {
        let reply = self.alex_sends("GET", BACKUP, None).await;
        assert_eq!(reply.status, StatusCode::OK, "backup: {}", reply.text);
        reply.body
    }

    pub async fn sam_joins_as_member(&self) -> Person {
        let sam = Person::signs_up(&self.home.app, "Sam").await;
        sam.joins_with(&self.home.join_code).await;
        sam
    }

    pub async fn alex_starts_a_new_household(&self) -> String {
        self.home.alex.starts_household("New place").await.id
    }

    pub async fn alex_in(
        &self,
        household_id: &str,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> Reply {
        self.home
            .alex
            .in_household(household_id, method, path, body)
            .await
    }
}

pub fn names_in(list: &Value) -> Vec<String> {
    list.as_array()
        .expect("a list")
        .iter()
        .map(|entry| {
            entry["name"]
                .as_str()
                .or(entry["title"].as_str())
                .unwrap_or_default()
                .to_string()
        })
        .collect()
}
