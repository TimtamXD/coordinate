import type { ReactNode } from "react";
import type { HouseholdAgent } from "../api/agents.types";
import type { Member } from "../api/household.types";
import type choices from "../../../server/src/avatars/choices.json";

export type PersonAvatar = (typeof choices.people)[number];
export type AgentAvatar = (typeof choices.agents)[number];
export type AvatarSize = "small" | "row" | "large";

export interface AgentDrawing {
  tone: string;
  art: ReactNode;
}

export type AvatarLook =
  | { kind: "person"; avatar: string; tone: string }
  | { kind: "agent"; avatar: string };

export interface AvatarProps {
  look: AvatarLook;
  label?: string;
  size?: AvatarSize;
}

export interface AvatarBook {
  people: Member[];
  agents: HouseholdAgent[];
}

export interface AvatarBookValue extends AvatarBook {
  reload: () => void;
}

export interface Actor {
  member_id: string;
  agent: string | null;
}

export interface ActorLooks {
  main: AvatarLook;
  badge?: AvatarLook;
}

export interface AvatarPickerProps {
  title: string;
  choices: AvatarLook[];
  current: string;
  onSave: (avatar: string) => Promise<void>;
  onClose: () => void;
}
