import type { Role, UnclaimedPerson } from "./account.types";

export type Cadence = "once" | "daily" | "weekly" | "fortnightly" | "monthly";
export type Place = "fridge" | "freezer" | "pantry" | "house";
export type Freshness = "expired" | "use_soon" | "fine" | "no_date";

export interface Member {
  id: string;
  name: string;
  colour: string;
  avatar: string;
  role: Role;
}


export interface MemberProfile extends Member {
  calendar_path: string;
}

export interface NewAgentKey {
  key: string;
}

export type Hosting = "home" | "cloud";

export interface HomeFromBeforeAccounts {
  name: string;
  people: UnclaimedPerson[];
}

export interface ServerStatus {
  hosting: Hosting;
  tunnel: TunnelStatus;
  home_from_before_accounts: HomeFromBeforeAccounts | null;
}

export type TunnelStatus =
  | { state: "off" }
  | { state: "opening" }
  | { state: "ready"; address: string }
  | { state: "stopped" };

export interface Chore {
  id: string;
  title: string;
  assignee_id: string | null;
  cadence: Cadence;
  minutes: number;
  starts_at: string | null;
  done_at: string | null;
  created_by: string;
}

export interface ChoreDraft {
  title: string;
  assignee_id?: string | null;
  cadence?: Cadence;
  minutes?: number;
  starts_at?: string | null;
}

export interface ItemView {
  id: string;
  name: string;
  place: Place;
  quantity: number;
  unit: string;
  use_by: string | null;
  low_at: number | null;
  added_by: string;
  freshness: Freshness;
  is_running_low: boolean;
}

export interface ItemDraft {
  name: string;
  place: Place;
  quantity: number;
  unit?: string;
  use_by?: string | null;
  low_at?: number | null;
}

export interface ShoppingDraft {
  name: string;
}

export interface ShoppingEntry {
  id: string;
  name: string;
  added_by: string;
  bought_at: string | null;
}

export interface ActivityEntry {
  id: string;
  member_id: string;
  member_name: string;
  agent: string | null;
  summary: string;
  record_kind: "chore" | "item" | "shopping_entry";
  record_id: string;
  happened_at: string;
  undone_at: string | null;
}

export interface ConversationNote {
  id: string;
  member_id: string;
  member_name: string;
  agent: string;
  transcript: string;
  summary: string;
  posted_at: string;
}

export interface TodayOverview {
  members: Member[];
  chores: Chore[];
  attention: ItemView[];
  shopping: ShoppingEntry[];
  notes: ConversationNote[];
  activity: ActivityEntry[];
}
