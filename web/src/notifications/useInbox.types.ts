import type { Inbox } from "../api/notifications.types";

export type InboxLoad = { state: "loading" } | { state: "failed" } | { state: "loaded"; inbox: Inbox };
