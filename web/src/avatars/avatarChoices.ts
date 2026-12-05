import choices from "../../../server/src/avatars/choices.json";
import { AGENT_DRAWINGS } from "./agentDrawings";
import type { AgentAvatar, AgentDrawing, AvatarLook, PersonAvatar } from "./avatar.types";
import { PERSON_DRAWINGS } from "./personDrawings";

export const PERSON_AVATARS = choices.people as PersonAvatar[];
export const AGENT_AVATARS = choices.agents as AgentAvatar[];

function isPersonAvatar(avatar: string): avatar is PersonAvatar {
  return (PERSON_AVATARS as string[]).includes(avatar);
}

function isAgentAvatar(avatar: string): avatar is AgentAvatar {
  return (AGENT_AVATARS as string[]).includes(avatar);
}

export function drawingFor(look: AvatarLook): AgentDrawing {
  if (look.kind === "agent") return AGENT_DRAWINGS[isAgentAvatar(look.avatar) ? look.avatar : AGENT_AVATARS[0]];
  return { tone: look.tone, art: PERSON_DRAWINGS[isPersonAvatar(look.avatar) ? look.avatar : PERSON_AVATARS[0]] };
}

export function personChoices(tone: string): AvatarLook[] {
  return PERSON_AVATARS.map((avatar) => ({ kind: "person", avatar, tone }));
}

export function agentChoices(): AvatarLook[] {
  return AGENT_AVATARS.map((avatar) => ({ kind: "agent", avatar }));
}
