import type { Billing, PlanName, StripePage } from "./billing.types";
import { request } from "./client";

export const billingApi = {
  plan: () => request<Billing>("GET", "/api/billing"),
  startCheckout: (plan: PlanName) => request<StripePage>("POST", "/api/billing/checkout", { plan }),
  manage: () => request<StripePage>("POST", "/api/billing/manage"),
};
