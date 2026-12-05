import type { AgentLook } from "./household.types";
import { request } from "./client";

export const avatarsApi = {
  agents: () => request<AgentLook[]>("GET", "/api/agents"),
  pickMine: (avatar: string) => request<void>("PUT", "/api/members/me/avatar", { avatar }),
  pickForAgent: (agentName: string, avatar: string) => request<void>("PUT", `/api/agents/${encodeURIComponent(agentName)}/avatar`, { avatar }),
};
