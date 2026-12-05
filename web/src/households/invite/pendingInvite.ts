const INVITE_KEY = "coordinate.invite";
const INVITE_ADDRESS = /^\/join\/?$/;
const JOIN_CODE = /^\d{8}$/;

export function rememberInviteFromAddress(): void {
  if (!INVITE_ADDRESS.test(window.location.pathname)) return;
  const joinCode = window.location.hash.slice(1);
  if (JOIN_CODE.test(joinCode)) localStorage.setItem(INVITE_KEY, joinCode);
  window.history.replaceState(null, "", "/");
}

export function pendingInvite(): string | null {
  return localStorage.getItem(INVITE_KEY);
}

export function forgetInvite(): void {
  localStorage.removeItem(INVITE_KEY);
}
