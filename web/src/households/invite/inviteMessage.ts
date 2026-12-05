import { spacedJoinCode } from "../joinCodeText";
import type { InviteDetails, LinkInviteDetails } from "./inviteMessage.types";

const THIS_COMPUTER_ONLY = ["localhost", "127.0.0.1", "[::1]"];

export function inviteLink(origin: string, joinCode: string): string {
  return `${origin}/join#${joinCode}`;
}

export function isReachableByOthers(origin: string): boolean {
  return !THIS_COMPUTER_ONLY.includes(new URL(origin).hostname);
}

function stepsToJoin({ joinCode, origin }: InviteDetails): string {
  if (!isReachableByOthers(origin)) return "1. Open Coordinate and make an account (or sign in).\n2. Then choose Join and type the code below.";
  return `1. Open this link and make an account (or sign in): ${inviteLink(origin, joinCode)}\n2. Tap Join. The code is already filled in.`;
}

function agentLine(origin: string, spacedCode: string): string {
  const alreadyConnected = `If your agent already uses Coordinate, tell it: “Join the household with code ${spacedCode}”.`;
  if (!isReachableByOthers(origin)) return `Using an AI agent? After joining, open People & agents and choose Connect your AI agent. ${alreadyConnected}`;
  return `Using an AI app like Claude, Grok or ChatGPT? After joining, paste ${origin}/mcp into it and sign in. ${alreadyConnected}`;
}

export function inviteMessage(invite: InviteDetails): string {
  const spacedCode = spacedJoinCode(invite.joinCode);
  return [
    `Join “${invite.householdName}” on Coordinate, where we share chores, the fridge and the shopping list.`,
    stepsToJoin(invite),
    `Code, if you need it: ${spacedCode} (works for 7 days)`,
    agentLine(invite.origin, spacedCode),
  ].join("\n\n");
}

export function invitePageLink(origin: string, token: string): string {
  return `${origin}/i/${token}`;
}

export function linkInviteMessage({ householdName, token, origin }: LinkInviteDetails): string {
  return [
    `Join ${householdName} on Coordinate, where we share chores, the fridge and the shopping list. Tap to join: ${invitePageLink(origin, token)}`,
    "Use Claude, Grok or ChatGPT? Add the same link to it.",
  ].join("\n\n");
}
