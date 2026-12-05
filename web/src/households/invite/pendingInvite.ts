const INVITE_KEY = "coordinate.invite";
const CODE_INVITE_ADDRESS = /^\/join\/?$/;
const LINK_INVITE_ADDRESS = /^\/i\/([0-9a-f]{32})\/?$/;
const APP_SIGN_IN_ADDRESS = "/oauth/authorize";
const JOIN_CODE = /^\d{8}$/;
const LINK_TOKEN = /^[0-9a-f]{32}$/;

function linkTokenIn(path: string): string | null {
  return LINK_INVITE_ADDRESS.exec(path)?.[1] ?? null;
}

function remember(invite: string): void {
  localStorage.setItem(INVITE_KEY, invite);
}

export function inviteTokenInResource(resource: string | null): string | null {
  return resource ? linkTokenIn(new URL(resource, window.location.origin).pathname) : null;
}

function rememberFromAppSignIn(): void {
  const token = inviteTokenInResource(new URLSearchParams(window.location.search).get("resource"));
  if (token) remember(token);
}

export function rememberInviteFromAddress(): void {
  const path = window.location.pathname;
  if (path === APP_SIGN_IN_ADDRESS) return rememberFromAppSignIn();
  const linkToken = linkTokenIn(path);
  const joinCode = CODE_INVITE_ADDRESS.test(path) ? window.location.hash.slice(1) : null;
  if (!linkToken && joinCode === null) return;
  if (linkToken) remember(linkToken);
  else if (joinCode && JOIN_CODE.test(joinCode)) remember(joinCode);
  window.history.replaceState(null, "", "/");
}

export function pendingInvite(): string | null {
  return localStorage.getItem(INVITE_KEY);
}

export function isInviteLink(invite: string | null): invite is string {
  return invite !== null && LINK_TOKEN.test(invite);
}

export function forgetInvite(): void {
  localStorage.removeItem(INVITE_KEY);
}
