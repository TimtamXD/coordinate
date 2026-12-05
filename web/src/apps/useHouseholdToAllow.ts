import { useState } from "react";
import { households as householdApi } from "../api/account";
import type { HouseholdSummary } from "../api/account.types";
import { forgetInvite, isInviteLink, pendingInvite } from "../households/invite/pendingInvite";
import { useInvitePreview } from "../households/invite/useInvitePreview";
import { forgetWelcome, pendingWelcome } from "../onboarding/welcome";

export function useHouseholdToAllow(households: HouseholdSummary[]) {
  const invite = pendingInvite();
  const { preview } = useInvitePreview(invite);
  const welcome = pendingWelcome();
  const [householdId, setHouseholdId] = useState(welcome?.householdId ?? households[0]?.id ?? "");
  const chosenName = welcome?.householdName ?? households.find((summary) => summary.id === householdId)?.name ?? null;
  const householdForApproval = async (): Promise<string> => {
    forgetWelcome();
    if (!preview || !isInviteLink(invite)) return householdId;
    const joined = await householdApi.join(invite);
    forgetInvite();
    return joined.household.id;
  };
  return {
    preview,
    householdId,
    setHouseholdId,
    householdName: preview?.household_name ?? (welcome ? chosenName : null),
    householdForApproval,
  };
}
