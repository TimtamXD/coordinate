import { spacedJoinCode } from "../joinCodeText";
import type { InviteDetails } from "./inviteMessage.types";

const THIS_COMPUTER_ONLY = ["localhost", "127.0.0.1", "[::1]"];

export function inviteLink(origin: string, joinCode: string): string {
  return `${origin}/join#${joinCode}`;
}

function isReachableByOthers(origin: string): boolean {
  return !THIS_COMPUTER_ONLY.includes(new URL(origin).hostname);
}

function stepsToJoin({ joinCode, origin }: InviteDetails): string {
  if (!isReachableByOthers(origin)) return "1. Open Coordinate and make an account (or sign in).\n2. Then choose Join and type the code below.";
  return `1. Open this link and make an account (or sign in): ${inviteLink(origin, joinCode)}\n2. Tap Join. The code is already filled in.`;
}

export function inviteMessage(invite: InviteDetails): string {
  const spacedCode = spacedJoinCode(invite.joinCode);
  return [
    `Join “${invite.householdName}” on Coordinate, where we share chores, the fridge and the shopping list.`,
    stepsToJoin(invite),
    `Code, if you need it: ${spacedCode} (works for 7 days)`,
    `Using an AI agent? After joining, open People & agents and choose Connect your AI agent. If your agent already uses Coordinate, tell it: “Join the household with code ${spacedCode}”.`,
  ].join("\n\n");
}
