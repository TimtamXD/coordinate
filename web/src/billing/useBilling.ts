import { billingApi } from "../api/billing";
import type { Billing, BillingOn } from "../api/billing.types";
import { useResource } from "../api/useResource";
import type { Resource } from "../api/useResource.types";

export function useBilling(reloadWhen = ""): Resource<Billing> {
  return useResource(billingApi.plan, reloadWhen);
}

export function billingIsOn(billing: Billing | null): billing is BillingOn {
  return billing?.billing === "on";
}
