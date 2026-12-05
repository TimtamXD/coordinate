mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::*;

#[tokio::test]
async fn an_owner_can_remove_someone_and_their_agent_key_stops_working_straight_away() {
    let home = TestHome::set_up().await;
    let (sam_id, sam_key) = home.invite_sam().await;

    let removed = home
        .alex
        .in_household(
            &home.household_id,
            "DELETE",
            &format!("/api/members/{sam_id}"),
            None,
        )
        .await;
    let with_sam_key = home.with_key(&sam_key, "GET", "/api/items", None).await;

    assert_eq!(
        (removed.status, with_sam_key.status),
        (StatusCode::NO_CONTENT, StatusCode::UNAUTHORIZED)
    );
}

#[tokio::test]
async fn someone_removed_can_no_longer_open_the_household_in_the_dashboard() {
    let home = TestHome::set_up().await;
    let sam = home.sam_joins().await;
    let sam_id = sam.member_id_in(&home.household_id).await;
    home.alex
        .in_household(
            &home.household_id,
            "DELETE",
            &format!("/api/members/{sam_id}"),
            None,
        )
        .await;

    let reply = sam
        .in_household(&home.household_id, "GET", "/api/items", None)
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn members_cannot_remove_anyone() {
    let home = TestHome::set_up().await;
    let sam = home.sam_joins().await;

    let reply = sam
        .in_household(
            &home.household_id,
            "DELETE",
            &format!("/api/members/{}", home.alex_id),
            None,
        )
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_members_agent_cannot_remove_anyone() {
    let home = TestHome::set_up().await;
    let (_, sam_key) = home.invite_sam().await;

    let reply = home
        .with_key(
            &sam_key,
            "DELETE",
            &format!("/api/members/{}", home.alex_id),
            None,
        )
        .await;

    assert_eq!(reply.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn an_owner_can_make_someone_else_an_owner() {
    let home = TestHome::set_up().await;
    let sam = home.sam_joins().await;
    let sam_id = sam.member_id_in(&home.household_id).await;

    home.alex
        .in_household(
            &home.household_id,
            "POST",
            &format!("/api/members/{sam_id}/owner"),
            None,
        )
        .await;
    let me = sam
        .in_household(&home.household_id, "GET", "/api/members/me", None)
        .await;

    assert_eq!(me.body["role"], json!("owner"));
}

#[tokio::test]
async fn a_member_can_leave_and_loses_access() {
    let home = TestHome::set_up().await;
    let sam = home.sam_joins().await;

    let left = sam
        .in_household(&home.household_id, "POST", "/api/household/leave", None)
        .await;
    let afterwards = sam
        .in_household(&home.household_id, "GET", "/api/items", None)
        .await;

    assert_eq!(
        (left.status, afterwards.status),
        (StatusCode::NO_CONTENT, StatusCode::FORBIDDEN)
    );
}

#[tokio::test]
async fn the_only_owner_cannot_leave_while_others_remain() {
    let home = TestHome::set_up().await;
    home.sam_joins().await;

    let reply = home
        .alex
        .in_household(&home.household_id, "POST", "/api/household/leave", None)
        .await;

    assert_eq!(
        (reply.status, reply.body["error"].clone()),
        (
            StatusCode::CONFLICT,
            json!(
                "You're the only owner of Our place. Make someone else an owner, then you can leave."
            )
        )
    );
}

#[tokio::test]
async fn the_last_person_cannot_leave_and_must_delete_the_household_instead() {
    let home = TestHome::set_up().await;

    let reply = home
        .alex
        .in_household(&home.household_id, "POST", "/api/household/leave", None)
        .await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn deleting_a_household_needs_its_exact_name() {
    let home = TestHome::set_up().await;

    let reply = home
        .alex
        .in_household(
            &home.household_id,
            "DELETE",
            "/api/household",
            Some(json!({"name": "our place?"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn deleting_a_household_removes_its_data_and_agent_keys() {
    let home = TestHome::set_up().await;
    home.as_alex("POST", "/api/items", Some(milk())).await;

    let deleted = home
        .alex
        .in_household(
            &home.household_id,
            "DELETE",
            "/api/household",
            Some(json!({"name": "Our place"})),
        )
        .await;
    let with_key = home.as_alex("GET", "/api/items", None).await;
    let account = home.alex.send("GET", "/api/account", None).await;

    assert_eq!(
        (
            deleted.status,
            with_key.status,
            account.body["households"].clone()
        ),
        (StatusCode::NO_CONTENT, StatusCode::UNAUTHORIZED, json!([]))
    );
}

#[tokio::test]
async fn a_household_with_other_people_cannot_be_deleted() {
    let home = TestHome::set_up().await;
    home.sam_joins().await;

    let reply = home
        .alex
        .in_household(
            &home.household_id,
            "DELETE",
            "/api/household",
            Some(json!({"name": "Our place"})),
        )
        .await;

    assert_eq!(reply.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn an_owner_can_rename_the_household() {
    let home = TestHome::set_up().await;

    home.alex
        .in_household(
            &home.household_id,
            "PATCH",
            "/api/household",
            Some(json!({"name": "The flat"})),
        )
        .await;
    let account = home.alex.send("GET", "/api/account", None).await;

    assert_eq!(account.body["households"][0]["name"], json!("The flat"));
}

#[tokio::test]
async fn someone_removed_is_told_plainly_so_the_dashboard_can_say_so() {
    let home = TestHome::set_up().await;
    let sam = home.sam_joins().await;
    let sam_id = sam.member_id_in(&home.household_id).await;
    home.alex
        .in_household(
            &home.household_id,
            "DELETE",
            &format!("/api/members/{sam_id}"),
            None,
        )
        .await;

    let reply = sam
        .in_household(&home.household_id, "GET", "/api/chores", None)
        .await;

    assert_eq!(
        (reply.status, reply.body["code"].clone()),
        (StatusCode::FORBIDDEN, json!("not_in_household"))
    );
}
