import { households } from "../api/account";
import { forgetInvite } from "../households/invite/pendingInvite";
import { chooseHousehold } from "../session/householdChoice";
import type { Welcome } from "./welcome.types";

const WELCOME_KEY = "coordinate.welcome";

function rememberWelcome(welcome: Welcome): void {
  sessionStorage.setItem(WELCOME_KEY, JSON.stringify(welcome));
  chooseHousehold(welcome.householdId);
}

export function pendingWelcome(): Welcome | null {
  const stored = sessionStorage.getItem(WELCOME_KEY);
  return stored ? (JSON.parse(stored) as Welcome) : null;
}

export function forgetWelcome(): void {
  sessionStorage.removeItem(WELCOME_KEY);
}

export async function startHouseholdNamed(name: string): Promise<void> {
  const started = await households.start(name);
  rememberWelcome({ householdId: started.household.id, householdName: started.household.name, joinCode: started.join_code });
}

export async function joinFromInvite(joinCode: string): Promise<void> {
  try {
    const joined = await households.join(joinCode);
    rememberWelcome({ householdId: joined.household.id, householdName: joined.household.name, joinCode: null });
  } finally {
    forgetInvite();
  }
}
