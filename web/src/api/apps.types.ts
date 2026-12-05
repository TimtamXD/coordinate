export interface AppConsent {
  name: string;
  returns_to: string;
}

export interface AppApproval {
  client_id: string;
  redirect_uri: string;
  code_challenge: string;
  code_challenge_method: string;
  state: string | null;
  household_id: string;
}

export interface ConnectedApp {
  id: string;
  name: string;
  returns_to: string;
  connected_at: string;
  last_used_at: string | null;
}
