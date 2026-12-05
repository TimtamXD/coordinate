const HOUSEHOLD_CHOICE = "coordinate.household";

export function chosenHouseholdId(): string | null {
  return localStorage.getItem(HOUSEHOLD_CHOICE);
}

export function chooseHousehold(householdId: string): void {
  localStorage.setItem(HOUSEHOLD_CHOICE, householdId);
}

export function forgetHouseholdChoice(): void {
  localStorage.removeItem(HOUSEHOLD_CHOICE);
}
