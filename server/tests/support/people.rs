use super::*;

#[derive(Clone)]
pub struct Person {
    pub app: Router,
    pub session: String,
    pub address: String,
}

impl Person {
    pub async fn signs_up(app: &Router, name: &str) -> Person {
        Person::signs_up_from(app, name, HOME_ADDRESS).await
    }

    pub async fn signs_up_from(app: &Router, name: &str, address: &str) -> Person {
        let reply = Visit::new(app)
            .from(address)
            .send(
                "POST",
                "/api/account/sign-up",
                Some(json!({"name": name, "email": email_for(name), "password": PASSWORD})),
            )
            .await;
        assert_eq!(
            reply.status,
            StatusCode::CREATED,
            "sign up {name}: {}",
            reply.text
        );
        Person {
            app: app.clone(),
            session: reply.session.expect("session cookie"),
            address: address.to_string(),
        }
    }

    pub async fn signs_in(app: &Router, name: &str) -> Person {
        let reply = Visit::new(app)
            .send(
                "POST",
                "/api/account/sign-in",
                Some(json!({"email": email_for(name), "password": PASSWORD})),
            )
            .await;
        Person {
            app: app.clone(),
            session: reply.session.expect("session cookie"),
            address: HOME_ADDRESS.to_string(),
        }
    }

    pub fn visit(&self) -> Visit {
        Visit::new(&self.app)
            .from(&self.address)
            .with_session(&self.session)
    }

    pub async fn send(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        self.visit().send(method, path, body).await
    }

    pub async fn in_household(
        &self,
        household_id: &str,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> Reply {
        self.visit()
            .in_household(household_id)
            .send(method, path, body)
            .await
    }

    pub async fn starts_household(&self, name: &str) -> StartedHousehold {
        let reply = self
            .send("POST", "/api/households", Some(json!({"name": name})))
            .await;
        assert_eq!(
            reply.status,
            StatusCode::CREATED,
            "start {name}: {}",
            reply.text
        );
        StartedHousehold {
            id: text_at(&reply.body, &["household", "id"]),
            join_code: text_at(&reply.body, &["join_code"]),
        }
    }

    pub async fn joins_with(&self, code: &str) -> Reply {
        self.send("POST", "/api/households/join", Some(json!({"code": code})))
            .await
    }

    pub async fn new_agent_key(&self, household_id: &str) -> String {
        let reply = self
            .in_household(household_id, "POST", "/api/members/me/key", None)
            .await;
        text_at(&reply.body, &["key"])
    }

    pub async fn member_id_in(&self, household_id: &str) -> String {
        let reply = self
            .in_household(household_id, "GET", "/api/members/me", None)
            .await;
        text_at(&reply.body, &["id"])
    }
}

pub struct StartedHousehold {
    pub id: String,
    pub join_code: String,
}

pub struct TestHome {
    pub app: Router,
    pub alex: Person,
    pub household_id: String,
    pub join_code: String,
    pub alex_key: String,
    pub alex_id: String,
}

impl TestHome {
    pub async fn set_up() -> TestHome {
        TestHome::set_up_on(fresh_app().await).await
    }

    pub async fn set_up_on(app: Router) -> TestHome {
        let alex = Person::signs_up(&app, "Alex").await;
        let household = alex.starts_household("Our place").await;
        let alex_key = alex.new_agent_key(&household.id).await;
        let alex_id = alex.member_id_in(&household.id).await;
        TestHome {
            app,
            alex,
            household_id: household.id,
            join_code: household.join_code,
            alex_key,
            alex_id,
        }
    }

    pub async fn as_alex(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        send(&self.app, method, path, Some(&self.alex_key), body).await
    }

    pub async fn with_key(
        &self,
        key: &str,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> Reply {
        send(&self.app, method, path, Some(key), body).await
    }

    pub async fn anonymous(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        send(&self.app, method, path, None, body).await
    }

    pub async fn alex_agent_uses(&self, tool: &str, arguments: Value) -> ToolAnswer {
        agent_uses(&self.app, &self.alex_key, tool, arguments).await
    }

    pub async fn people_in_dashboard(&self) -> Value {
        self.alex
            .in_household(&self.household_id, "GET", "/api/members", None)
            .await
            .body
    }

    pub async fn sam_joins(&self) -> Person {
        let sam = Person::signs_up(&self.app, "Sam").await;
        sam.joins_with(&self.join_code).await;
        sam
    }

    pub async fn invite_sam(&self) -> (String, String) {
        let sam = self.sam_joins().await;
        (
            sam.member_id_in(&self.household_id).await,
            sam.new_agent_key(&self.household_id).await,
        )
    }
}
