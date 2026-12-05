mod support;

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::*;

struct ClaimedHome {
    app: axum::Router,
    _folder: tempfile::TempDir,
    alex: Person,
    household_id: String,
    join_code: String,
}

async fn alex_claims_the_home() -> ClaimedHome {
    let (app, folder) = app_on_home_from_version_0_1().await;
    let alex = Person::signs_up(&app, "Alex").await;
    let claimed = alex
        .send(
            "POST",
            "/api/households/claim-from-before",
            Some(json!({"member_id": "alex-id"})),
        )
        .await;
    ClaimedHome {
        household_id: text_at(&claimed.body, &["household", "id"]),
        join_code: text_at(&claimed.body, &["join_code"]),
        app,
        _folder: folder,
        alex,
    }
}

#[tokio::test]
async fn sam_can_claim_their_old_self_after_their_agent_already_posted_a_note() {
    let home = alex_claims_the_home().await;
    let sam = Person::signs_up(&home.app, "Sam").await;
    sam.joins_with(&home.join_code).await;
    let sam_key = sam.new_agent_key(&home.household_id).await;
    agent_uses(
        &home.app,
        &sam_key,
        "post_conversation_note",
        json!({"transcript": "We need oat milk", "summary": "Shopping"}),
    )
    .await;

    let claim = sam
        .in_household(
            &home.household_id,
            "POST",
            "/api/members/me/claim",
            Some(json!({"member_id": "sam-id"})),
        )
        .await;
    let notes = home
        .alex
        .in_household(&home.household_id, "GET", "/api/notes", None)
        .await;

    let summaries: Vec<Value> = notes
        .body
        .as_array()
        .expect("notes")
        .iter()
        .map(|note| note["summary"].clone())
        .collect();
    assert_eq!((claim.status, summaries.len()), (StatusCode::NO_CONTENT, 2));
}

#[tokio::test]
async fn an_owner_cannot_make_an_unclaimed_person_an_owner() {
    let home = alex_claims_the_home().await;

    let reply = home
        .alex
        .in_household(
            &home.household_id,
            "POST",
            "/api/members/sam-id/owner",
            None,
        )
        .await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
}
