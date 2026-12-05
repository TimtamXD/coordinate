import { request } from "./client";
import type { Progress } from "./games.types";

export const gamesApi = {
  progress: () => request<Progress>("GET", "/api/progress"),
  setTeamGoal: (treat: string, goalMinutes: number) => request<void>("PUT", "/api/team-goal", { treat, goal_minutes: goalMinutes }),
  showGames: (shown: boolean) => request<void>("PUT", "/api/games-shown", { shown }),
};
