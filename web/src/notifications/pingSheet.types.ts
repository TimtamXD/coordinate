import type { Member } from "../api/household.types";

export type PingTiming = "now" | "later";

export interface PingTarget {
  person: Member;
  isYou: boolean;
}
