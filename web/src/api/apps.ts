import type { AppApproval, AppConsent, ConnectedApp } from "./apps.types";
import { request } from "./client";

export const apps = {
  consent: (clientId: string, returnAddress: string) =>
    request<AppConsent>("GET", `/api/oauth/client?${new URLSearchParams({ client_id: clientId, redirect_uri: returnAddress })}`),
  approve: (approval: AppApproval) => request<{ redirect_to: string }>("POST", "/api/oauth/approve", approval),
  connected: () => request<ConnectedApp[]>("GET", "/api/oauth/connections"),
  disconnect: (connectionId: string) => request<void>("DELETE", `/api/oauth/connections/${connectionId}`),
};
