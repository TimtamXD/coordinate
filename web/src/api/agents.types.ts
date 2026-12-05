export interface HouseholdAgent {
  name: string;
  given_name: string;
  avatar: string;
  person: string;
  member_id: string;
  is_mine: boolean;
  connection_id: string | null;
  last_used_at: string | null;
}
