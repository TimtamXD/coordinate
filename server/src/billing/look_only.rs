use axum::http::Method;

const READ_ONLY_METHODS: [Method; 3] = [Method::GET, Method::HEAD, Method::OPTIONS];

pub const CHANGES_ALLOWED_WHILE_LOOK_ONLY: [(&str, &str); 19] = [
    ("POST", "/api/billing/checkout"),
    ("POST", "/api/billing/manage"),
    ("POST", "/api/household/leave"),
    ("DELETE", "/api/household"),
    ("DELETE", "/api/household/invite-link"),
    ("DELETE", "/api/members/{member_id}"),
    ("POST", "/api/members/{member_id}/owner"),
    ("POST", "/api/members/me/key"),
    ("POST", "/api/members/me/claim"),
    ("POST", "/api/pings/{ping_id}/read"),
    ("POST", "/api/notifications/inbox/seen"),
    ("PUT", "/api/notifications/settings"),
    ("POST", "/api/notifications/devices"),
    ("POST", "/api/notifications/devices/forget"),
    ("POST", "/api/notifications/devices/test"),
    ("PUT", "/api/games-shown"),
    ("DELETE", "/api/feedback/{feedback_id}"),
    ("DELETE", "/api/oauth/connections/{connection_id}"),
    ("POST", "/api/backup/restore/preview"),
];

pub const TOOLS_ALLOWED_WHILE_LOOK_ONLY: [&str; 38] = [
    "who_am_i",
    "list_people",
    "list_chores",
    "fair_share",
    "list_inventory",
    "what_needs_attention",
    "list_shopping",
    "recent_changes",
    "read_inbox",
    "list_agents",
    "list_pings",
    "mark_ping_read",
    "read_notifications",
    "mark_notifications_seen",
    "list_reminders",
    "notification_settings",
    "change_notification_settings",
    "read_progress",
    "show_games",
    "household_overview",
    "read_event_log",
    "stop_invite_link",
    "remove_person",
    "make_owner",
    "leave_household",
    "delete_household",
    "list_my_households",
    "start_household",
    "join_household",
    "replace_my_key",
    "send_feedback",
    "list_my_feedback",
    "delete_feedback",
    "download_backup",
    "download_spreadsheet",
    "read_billing",
    "start_checkout",
    "manage_billing",
];

pub fn request_changes_things(method: &Method, route: &str) -> bool {
    if READ_ONLY_METHODS.contains(method) {
        return false;
    }
    !CHANGES_ALLOWED_WHILE_LOOK_ONLY
        .iter()
        .any(|(allowed_method, allowed_route)| {
            method.as_str() == *allowed_method && route == *allowed_route
        })
}

pub fn tool_changes_things(tool_name: &str) -> bool {
    !TOOLS_ALLOWED_WHILE_LOOK_ONLY.contains(&tool_name)
}
