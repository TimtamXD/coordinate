import type { HouseholdAgent } from "../../src/api/agents.types";
import type { Chore, ItemView, Member } from "../../src/api/household.types";

export function member(name: string, overrides: Partial<Member> = {}): Member {
  return { id: name.toLowerCase(), name, colour: "#3d74b8", avatar: "sunny", role: "member", ...overrides };
}

export function agent(name: string, overrides: Partial<HouseholdAgent> = {}): HouseholdAgent {
  return { name, given_name: name, avatar: "beep", person: "Alex", member_id: "alex", is_mine: true, connection_id: null, last_used_at: null, ...overrides };
}

export function chore(title: string, overrides: Partial<Chore> = {}): Chore {
  return {
    id: title.toLowerCase().replaceAll(" ", "-"),
    title,
    assignee_id: null,
    cadence: "once",
    minutes: 30,
    starts_at: null,
    done_at: null,
    created_by: "alex",
    ...overrides,
  };
}

export function item(name: string, overrides: Partial<ItemView> = {}): ItemView {
  return {
    id: name.toLowerCase(),
    name,
    place: "fridge",
    quantity: 1,
    unit: "",
    use_by: null,
    low_at: null,
    added_by: "alex",
    freshness: "no_date",
    is_running_low: false,
    ...overrides,
  };
}
