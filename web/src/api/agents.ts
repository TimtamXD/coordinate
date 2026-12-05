import type { HouseholdAgent } from "./agents.types";
import { request } from "./client";

export const agents = {
  list: () => request<HouseholdAgent[]>("GET", "/api/agents"),
  rename: (agent: string, name: string) => request<void>("POST", "/api/agents/rename", { agent, name }),
};
