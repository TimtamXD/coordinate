export type Role = "owner" | "member";

export interface HouseholdSummary {
  id: string;
  name: string;
  role: Role;
}

export interface AccountOverview {
  name: string;
  email: string;
  households: HouseholdSummary[];
  signed_in_devices: number;
}

export interface RecoveryCode {
  recovery_code: string;
}

export interface HouseholdName {
  id: string;
  name: string;
}

export interface StartedHousehold {
  household: HouseholdName;
  join_code: string;
  join_code_expires_at: string;
}

export interface UnclaimedPerson {
  id: string;
  name: string;
}

export interface JoinedHousehold {
  household: HouseholdName;
  unclaimed_people: UnclaimedPerson[];
}

export interface NewJoinCode {
  join_code: string;
  join_code_expires_at: string;
}

export interface InviteLink {
  token: string;
  expires_at: string;
}

export interface InvitePreview {
  household_name: string;
  invited_by: string;
  people: number;
}
