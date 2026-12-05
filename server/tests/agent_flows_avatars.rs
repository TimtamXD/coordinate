mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::*;

const PERSON_AVATARS: [&str; 6] = ["sunny", "blossom", "starry", "cloudy", "pebble", "peachy"];
const AGENT_AVATARS: [&str; 6] = ["beep", "visor", "bolt", "orbit", "sprout", "pixel"];

struct AvatarHome {
    home: TestHome,
}

impl AvatarHome {
    async fn set_up() -> AvatarHome {
        AvatarHome {
            home: TestHome::set_up().await,
        }
    }

    async fn with_grok_connected() -> AvatarHome {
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

    async fn alex_sees(&self, path: &str) -> Value {
        self.alex_sends("GET", path, None).await.body
    }

    async fn alex_sends(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        self.home
            .alex
            .in_household(&self.home.household_id, method, path, body)
            .await
    }

    async fn alexs_avatar(&self) -> Value {
        self.alex_sees("/api/members").await[0]["avatar"].clone()
    }

    async fn agents(&self) -> Value {
        self.alex_sees("/api/agents").await
    }

    async fn alex_picks(&self, avatar: &str) -> Reply {
        self.alex_sends(
            "PUT",
            "/api/members/me/avatar",
            Some(json!({"avatar": avatar})),
        )
        .await
    }

    async fn alex_gives_agent(&self, agent: &str, avatar: &str) -> Reply {
        self.alex_sends(
            "PUT",
            &format!("/api/agents/{agent}/avatar"),
            Some(json!({"avatar": avatar})),
        )
        .await
    }
}

fn is_one_of(choices: &[&str], avatar: &Value) -> bool {
    choices.iter().any(|choice| avatar == &json!(choice))
}

#[tokio::test]
async fn everyone_starts_with_a_fun_avatar_that_stays_the_same() {
    let avatars = AvatarHome::set_up().await;

    let first_look = avatars.alexs_avatar().await;
    let second_look = avatars.alexs_avatar().await;

    assert!(
        is_one_of(&PERSON_AVATARS, &first_look) && first_look == second_look,
        "{first_look}"
    );
}

#[tokio::test]
async fn a_person_can_pick_their_own_avatar() {
    let avatars = AvatarHome::set_up().await;

    let reply = avatars.alex_picks("cloudy").await;

    assert_eq!(
        (reply.status, avatars.alexs_avatar().await),
        (StatusCode::NO_CONTENT, json!("cloudy"))
    );
}

#[tokio::test]
async fn a_person_cannot_pick_an_avatar_that_does_not_exist_or_belongs_to_agents() {
    let avatars = AvatarHome::set_up().await;
    let before = avatars.alexs_avatar().await;

    let made_up = avatars.alex_picks("dragon").await;
    let robot = avatars.alex_picks("beep").await;

    assert_eq!(
        (
            made_up.status,
            robot.status,
            made_up.body["error"]
                .as_str()
                .unwrap_or_default()
                .contains("sunny"),
            avatars.alexs_avatar().await
        ),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            StatusCode::UNPROCESSABLE_ENTITY,
            true,
            before
        )
    );
}

#[tokio::test]
async fn a_home_with_no_agents_lists_none() {
    let avatars = AvatarHome::set_up().await;

    assert_eq!(avatars.agents().await, json!([]));
}

#[tokio::test]
async fn a_connected_agent_is_listed_with_a_robot_avatar() {
    let avatars = AvatarHome::with_grok_connected().await;

    let agents = avatars.agents().await;

    assert_eq!(agents[0]["name"], json!("Grok"));
    assert!(is_one_of(&AGENT_AVATARS, &agents[0]["avatar"]), "{agents}");
}

#[tokio::test]
async fn a_person_can_give_an_agent_a_new_avatar() {
    let avatars = AvatarHome::with_grok_connected().await;

    let reply = avatars.alex_gives_agent("Grok", "sprout").await;

    assert_eq!(
        (reply.status, avatars.agents().await),
        (
            StatusCode::NO_CONTENT,
            json!([{"name": "Grok", "avatar": "sprout"}])
        )
    );
}

#[tokio::test]
async fn an_agent_cannot_get_a_person_avatar_or_a_made_up_name() {
    let avatars = AvatarHome::with_grok_connected().await;

    let person_look = avatars.alex_gives_agent("Grok", "sunny").await;
    let unknown_agent = avatars.alex_gives_agent("Nobody", "beep").await;

    assert_eq!(
        (person_look.status, unknown_agent.status),
        (StatusCode::UNPROCESSABLE_ENTITY, StatusCode::NOT_FOUND)
    );
}

#[tokio::test]
async fn an_agents_avatar_in_one_household_does_not_change_it_in_another() {
    let avatars = AvatarHome::with_grok_connected().await;
    let mums_house = avatars.home.alex.starts_household("Mum's house").await;
    let mums_key = avatars.home.alex.new_agent_key(&mums_house.id).await;
    avatars
        .home
        .with_key(
            &mums_key,
            "POST",
            "/mcp",
            Some(rpc("initialize", json!({"clientInfo": {"name": "Grok"}}))),
        )
        .await;
    avatars
        .home
        .alex
        .in_household(
            &mums_house.id,
            "PUT",
            "/api/agents/Grok/avatar",
            Some(json!({"avatar": "pixel"})),
        )
        .await;
    avatars.alex_gives_agent("Grok", "orbit").await;

    let at_mums = avatars
        .home
        .alex
        .in_household(&mums_house.id, "GET", "/api/agents", None)
        .await
        .body;

    assert_eq!(at_mums[0]["avatar"], json!("pixel"));
}

#[tokio::test]
async fn an_agent_can_pick_its_own_avatar_and_its_persons() {
    let avatars = AvatarHome::with_grok_connected().await;

    let own = avatars
        .home
        .alex_agent_uses("set_agent_avatar", json!({"avatar": "visor"}))
        .await;
    let persons = avatars
        .home
        .alex_agent_uses("set_person_avatar", json!({"avatar": "starry"}))
        .await;
    let listed = avatars.home.alex_agent_uses("list_agents", json!({})).await;

    assert_eq!(
        (
            own.is_error,
            persons.is_error,
            listed.json(),
            avatars.alexs_avatar().await
        ),
        (
            false,
            false,
            json!([{"name": "Grok", "avatar": "visor"}]),
            json!("starry")
        )
    );
}

#[tokio::test]
async fn an_agent_can_give_another_agent_in_the_home_a_new_avatar() {
    let avatars = AvatarHome::with_grok_connected().await;
    let (_, sams_key) = avatars.home.invite_sam().await;
    avatars
        .home
        .with_key(
            &sams_key,
            "POST",
            "/mcp",
            Some(rpc("initialize", json!({"clientInfo": {"name": "Claude"}}))),
        )
        .await;

    let answer = avatars
        .home
        .alex_agent_uses(
            "set_agent_avatar",
            json!({"avatar": "bolt", "agent_name": "Claude"}),
        )
        .await;

    assert!(!answer.is_error, "{}", answer.text);
    assert!(
        avatars
            .agents()
            .await
            .as_array()
            .unwrap()
            .contains(&json!({"name": "Claude", "avatar": "bolt"}))
    );
}

#[tokio::test]
async fn an_agent_that_never_said_its_name_is_told_to_name_the_agent() {
    let avatars = AvatarHome::set_up().await;

    let answer = avatars
        .home
        .alex_agent_uses("set_agent_avatar", json!({"avatar": "visor"}))
        .await;

    assert!(
        answer.is_error && answer.text.contains("agent_name"),
        "{}",
        answer.text
    );
}

#[tokio::test]
async fn people_listed_to_agents_show_their_avatar() {
    let avatars = AvatarHome::set_up().await;
    avatars.alex_picks("pebble").await;

    let people = avatars.home.alex_agent_uses("list_people", json!({})).await;

    assert_eq!(people.json()[0]["avatar"], json!("pebble"));
}
