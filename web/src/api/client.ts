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

async function sendText(method: string, path: string, text?: string): Promise<Response> {
  try {
    return await fetch(path, { method, headers: headers(), credentials: "same-origin", body: text });
  } catch {
    throw new ApiProblem("stopped", STOPPED_MESSAGE);
  }
}

function send(method: string, path: string, body?: unknown): Promise<Response> {
  return sendText(method, path, body === undefined ? undefined : JSON.stringify(body));
}

async function problemFrom(response: Response): Promise<ApiProblem> {
  const reply = await response.json().catch(() => ({ error: STOPPED_MESSAGE }));
  if (response.status === UNAUTHORISED) return new ApiProblem("signed_out", reply.error ?? "You're signed out.");
  if (reply.code === NOT_IN_HOUSEHOLD) return new ApiProblem("not_in_household", reply.error);
  if (response.status === SOMEONE_ELSE_UNAVAILABLE && reply.error) return new ApiProblem("refused", reply.error);
  return new ApiProblem(response.status >= SERVER_TROUBLE ? "stopped" : "refused", reply.error ?? "That didn't work.");
}

async function answered(sending: Promise<Response>): Promise<Response> {
  try {
    const response = await sending;
    if (!response.ok) throw await problemFrom(response);
    return response;
  } catch (problem) {
    if (problem instanceof ApiProblem && problem.kind !== "refused") reportProblem(problem);
    throw problem;
  }
}

export async function request<Reply>(method: string, path: string, body?: unknown): Promise<Reply> {
  const response = await answered(send(method, path, body));
  return (response.status === NO_CONTENT || response.headers.get("content-length") === "0" ? undefined : await response.json()) as Reply;
}

export async function sendFile<Reply>(path: string, fileText: string): Promise<Reply> {
  const response = await answered(sendText("POST", path, fileText));
  return (await response.json()) as Reply;
}

const FILE_NAME_IN_HEADER = /filename="([^"]+)"/;

export async function downloadFile(path: string): Promise<void> {
  const response = await answered(sendText("GET", path));
  const fileName = FILE_NAME_IN_HEADER.exec(response.headers.get("content-disposition") ?? "")?.[1] ?? "coordinate-download";
  const address = URL.createObjectURL(await response.blob());
  const link = document.createElement("a");
  link.href = address;
  link.download = fileName;
  link.click();
  URL.revokeObjectURL(address);
}
