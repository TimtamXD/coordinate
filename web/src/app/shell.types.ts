import type { AccountOverview, HouseholdSummary } from "../api/account.types";

export interface ShellProps {
  overview: AccountOverview;
  current: HouseholdSummary;
  onSwitch: (householdId: string) => void;
  onChooseAnother: () => void;
  onChanged: () => void;
  onSignOut: () => void;
}

export interface HouseholdContextValue {
  overview: AccountOverview;
  current: HouseholdSummary;
  onChanged: () => void;
  onSignOut: () => void;
}

export interface AccountSheetProps {
  onClose: () => void;
  onSwitch: (householdId: string) => void;
  onChooseAnother: () => void;
}

export interface AccountButtonProps {
  className: string;
  showsName: boolean;
  onSwitch: (householdId: string) => void;
  onChooseAnother: () => void;
}
