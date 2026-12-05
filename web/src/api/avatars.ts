import { request } from "./client";

export const avatarsApi = {
  pickMine: (avatar: string) => request<void>("PUT", "/api/members/me/avatar", { avatar }),
  pickForAgent: (agent: string, avatar: string) => request<void>("PUT", "/api/agents/avatar", { agent, avatar }),
};
