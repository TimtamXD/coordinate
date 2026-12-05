import type { AgentLook, Member } from "../api/household.types";
import { AGENT_AVATARS, PERSON_AVATARS } from "./avatarChoices";
import type { Actor, ActorLooks, AvatarBook, AvatarLook } from "./avatar.types";

const FNV_OFFSET = 2_166_136_261;
const FNV_PRIME = 16_777_619;
const FORMER_MEMBER_TONE = "stone";

function stableNumber(seed: string): number {
  return [...new TextEncoder().encode(seed)].reduce((hash, byte) => Math.imul(hash ^ byte, FNV_PRIME) >>> 0, FNV_OFFSET);
}

export function personLook(person: Member): AvatarLook {
  return { kind: "person", avatar: person.avatar, tone: person.colour };
}

export function personLookWithId(people: Member[], memberId: string): AvatarLook {
  const person = people.find((candidate) => candidate.id === memberId);
  return person ? personLook(person) : { kind: "person", avatar: PERSON_AVATARS[0], tone: FORMER_MEMBER_TONE };
}

export function agentLookNamed(agents: AgentLook[], agentName: string): AvatarLook {
  const agent = agents.find((candidate) => candidate.name.toLowerCase() === agentName.toLowerCase());
  const startingRobot = AGENT_AVATARS[stableNumber(agentName.toLowerCase()) % AGENT_AVATARS.length];
  return { kind: "agent", avatar: agent?.avatar ?? startingRobot };
}

export function actorLooks(book: AvatarBook, actor: Actor): ActorLooks {
  const person = personLookWithId(book.people, actor.member_id);
  return actor.agent ? { main: agentLookNamed(book.agents, actor.agent), badge: person } : { main: person };
}
