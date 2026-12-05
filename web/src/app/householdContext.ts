import { createContext, useContext } from "react";
import type { HouseholdContextValue } from "./shell.types";

export const HouseholdContext = createContext<HouseholdContextValue | null>(null);

export function useHousehold(): HouseholdContextValue {
  const value = useContext(HouseholdContext);
  if (!value) throw new Error("useHousehold needs the household shell around it");
  return value;
}
