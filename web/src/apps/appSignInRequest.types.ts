export interface AppSignInRequest {
  clientId: string;
  returnAddress: string;
  challenge: string;
  challengeMethod: string;
  state: string | null;
  inviteToken: string | null;
}
