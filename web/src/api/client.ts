import { chosenHouseholdId } from "../session/householdChoice";
import { ApiProblem, reportProblem } from "./problems";

const UNAUTHORISED = 401;
const NO_CONTENT = 204;
const SERVER_TROUBLE = 500;
const SOMEONE_ELSE_UNAVAILABLE = 503;
const NOT_IN_HOUSEHOLD = "not_in_household";
const STOPPED_MESSAGE = "Can't reach Coordinate. If it runs on your computer, start it again. Then refresh this page.";

function headers(): Record<string, string> {
  const householdId = chosenHouseholdId();
  return {
    "content-type": "application/json",
    "x-coordinate": "1",
    ...(householdId ? { "x-coordinate-household": householdId } : {}),
  };
}

async function send(method: string, path: string, body?: unknown): Promise<Response> {
  try {
    return await fetch(path, { method, headers: headers(), credentials: "same-origin", body: body === undefined ? undefined : JSON.stringify(body) });
  } catch {
    throw new ApiProblem("stopped", STOPPED_MESSAGE);
  }
}

async function problemFrom(response: Response): Promise<ApiProblem> {
  const reply = await response.json().catch(() => ({ error: STOPPED_MESSAGE }));
  if (response.status === UNAUTHORISED) return new ApiProblem("signed_out", reply.error ?? "You're signed out.");
  if (reply.code === NOT_IN_HOUSEHOLD) return new ApiProblem("not_in_household", reply.error);
  if (response.status === SOMEONE_ELSE_UNAVAILABLE && reply.error) return new ApiProblem("refused", reply.error);
  return new ApiProblem(response.status >= SERVER_TROUBLE ? "stopped" : "refused", reply.error ?? "That didn't work.");
}

export async function request<Reply>(method: string, path: string, body?: unknown): Promise<Reply> {
  try {
    const response = await send(method, path, body);
    if (!response.ok) throw await problemFrom(response);
    return (response.status === NO_CONTENT || response.headers.get("content-length") === "0" ? undefined : await response.json()) as Reply;
  } catch (problem) {
    if (problem instanceof ApiProblem && problem.kind !== "refused") reportProblem(problem);
    throw problem;
  }
}
