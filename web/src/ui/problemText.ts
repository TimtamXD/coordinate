import { ApiProblem } from "../api/problems";

export function problemText(problem: unknown): string {
  return problem instanceof ApiProblem ? problem.message : "That didn't work. Try again.";
}
