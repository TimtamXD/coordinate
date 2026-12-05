import { request } from "./client";
import type { AccountOverview, InviteLink, InvitePreview, JoinedHousehold, NewJoinCode, RecoveryCode, StartedHousehold } from "./account.types";

export const account = {
  overview: () => request<AccountOverview>("GET", "/api/account"),
  signUp: (name: string, email: string, password: string) => request<RecoveryCode>("POST", "/api/account/sign-up", { name, email, password }),
  signIn: (email: string, password: string) => request<void>("POST", "/api/account/sign-in", { email, password }),
  signOut: () => request<void>("POST", "/api/account/sign-out"),
  signOutEverywhere: () => request<void>("POST", "/api/account/sign-out-everywhere"),
  resetPassword: (email: string, recoveryCode: string, newPassword: string) =>
    request<RecoveryCode>("POST", "/api/account/reset-password", { email, recovery_code: recoveryCode, new_password: newPassword }),
  changePassword: (currentPassword: string, newPassword: string) =>
    request<void>("POST", "/api/account/password", { current_password: currentPassword, new_password: newPassword }),
  deleteAccount: (password: string) => request<void>("DELETE", "/api/account", { password }),
};

export const households = {
  start: (name: string) => request<StartedHousehold>("POST", "/api/households", { name }),
  join: (code: string) => request<JoinedHousehold>("POST", "/api/households/join", { code }),
  claimPerson: (memberId: string) => request<void>("POST", "/api/members/me/claim", { member_id: memberId }),
  claimHomeFromBefore: (memberId: string) => request<StartedHousehold>("POST", "/api/households/claim-from-before", { member_id: memberId }),
  rename: (name: string) => request<void>("PATCH", "/api/household", { name }),
  newJoinCode: () => request<NewJoinCode>("POST", "/api/household/join-code"),
  inviteLink: () => request<InviteLink>("POST", "/api/household/invite-link"),
  stopInviteLink: () => request<void>("DELETE", "/api/household/invite-link"),
  invitePreview: (token: string) => request<InvitePreview>("GET", `/api/invites/${token}`),
  leave: () => request<void>("POST", "/api/household/leave"),
  deleteHousehold: (name: string) => request<void>("DELETE", "/api/household", { name }),
  removePerson: (memberId: string) => request<void>("DELETE", `/api/members/${memberId}`),
  makeOwner: (memberId: string) => request<void>("POST", `/api/members/${memberId}/owner`),
};
