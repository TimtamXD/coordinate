import { inviteTokenInResource } from "../households/invite/pendingInvite";
import type { AppSignInRequest } from "./appSignInRequest.types";

const ALLOW_PAGE = "/oauth/authorize";

export function appSignInRequest(): AppSignInRequest | null {
  if (window.location.pathname !== ALLOW_PAGE) return null;
  const query = new URLSearchParams(window.location.search);
  return {
    clientId: query.get("client_id") ?? "",
    returnAddress: query.get("redirect_uri") ?? "",
    challenge: query.get("code_challenge") ?? "",
    challengeMethod: query.get("code_challenge_method") ?? "",
    state: query.get("state"),
    inviteToken: inviteTokenInResource(query.get("resource")),
  };
}

export function refusalAddress(request: AppSignInRequest): string {
  const answer = new URLSearchParams({ error: "access_denied", ...(request.state ? { state: request.state } : {}) });
  const joiner = request.returnAddress.includes("?") ? "&" : "?";
  return `${request.returnAddress}${joiner}${answer}`;
}
