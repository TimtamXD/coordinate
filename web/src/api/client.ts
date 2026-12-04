import { savedKey } from "../session/keyStore";
import { ApiProblem, reportProblem } from "./problems";

const UNAUTHORISED = 401;
const NO_CONTENT = 204;
const STOPPED_MESSAGE = "Coordinate has stopped. Run coordinate again, then refresh this page.";

async function send(method: string, path: string, body?: unknown): Promise<Response> {
  const key = savedKey();
  const headers: Record<string, string> = { "content-type": "application/json" };
  if (key) headers.authorization = `Bearer ${key}`;
  try {
    return await fetch(path, { method, headers, body: body === undefined ? undefined : JSON.stringify(body) });
  } catch {
    throw new ApiProblem("stopped", STOPPED_MESSAGE);
  }
}

async function problemFrom(response: Response): Promise<ApiProblem> {
  if (response.status === UNAUTHORISED) return new ApiProblem("signed_out", "This browser's key no longer works.");
  const reply = await response.json().catch(() => ({ error: STOPPED_MESSAGE }));
  return new ApiProblem(response.status >= 500 ? "stopped" : "refused", reply.error ?? "That didn't work.");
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
