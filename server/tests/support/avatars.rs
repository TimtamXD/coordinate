use super::*;

pub struct AvatarHome {
    pub home: TestHome,
}

impl AvatarHome {
    pub async fn set_up() -> AvatarHome {
        AvatarHome {
            home: TestHome::set_up().await,
        }
    }

    pub async fn with_grok_connected() -> AvatarHome {
        let avatars = AvatarHome::set_up().await;
        avatars
            .home
            .as_alex(
                "POST",
                "/mcp",
                Some(rpc("initialize", json!({"clientInfo": {"name": "Grok"}}))),
            )
            .await;
        avatars
    }

    pub async fn alex_sees(&self, path: &str) -> Value {
        self.alex_sends("GET", path, None).await.body
    }

    pub async fn alex_sends(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        self.home
            .alex
            .in_household(&self.home.household_id, method, path, body)
            .await
    }

    pub async fn alexs_avatar(&self) -> Value {
        self.alex_sees("/api/members").await[0]["avatar"].clone()
    }

    pub async fn agents(&self) -> Value {
        self.alex_sees("/api/agents").await
    }

    pub async fn alex_picks(&self, avatar: &str) -> Reply {
        self.alex_sends(
            "PUT",
            "/api/members/me/avatar",
            Some(json!({"avatar": avatar})),
        )
        .await
    }

    pub async fn alex_gives_agent(&self, agent: &str, avatar: &str) -> Reply {
        self.alex_sends(
            "PUT",
            &format!("/api/agents/{agent}/avatar"),
            Some(json!({"avatar": avatar})),
        )
        .await
    }
}
