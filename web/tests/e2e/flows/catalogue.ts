import type { UserFlow } from "./catalogue.types";

export const USER_FLOWS: UserFlow[] = [
  { id: "set-up-a-home", name: "Set up a new home", isBuilt: true, steps: ["Open Coordinate for the first time", "Name your home and yourself", "Land on your empty home page"] , agent: { humanOnly: "An agent needs a key, and the first key comes from setting up the home." } },
  { id: "setup-needs-your-name", name: "Set up without your name", isBuilt: true, steps: ["Leave your name empty and press Start", "See that your name is needed"] , agent: { humanOnly: "An agent needs a key, and the first key comes from setting up the home." } },
  { id: "plan-a-chore", name: "Plan a chore", isBuilt: true, steps: ["Open Chores", "Open the new chore form", "Fill in the chore", "See it on this week", "See it on the home page"] , agent: { tools: ["add_chore", "list_chores"], test: "an_agent_can_plan_a_chore" } },
  { id: "chore-for-later", name: "Save a chore for later", isBuilt: true, steps: ["Add a chore with no time", "Find it in Not planned yet"] , agent: { tools: ["add_chore", "list_chores"], test: "an_agent_can_save_a_chore_for_later" } },
  { id: "tick-off-and-undo", name: "Tick off a chore", isBuilt: true, steps: ["See today’s chore on the home page", "Tick it off", "Undo it"] , agent: { tools: ["tick_off_chore", "recent_changes", "undo_change"], test: "an_agent_can_tick_off_a_chore_and_undo_it" } },
  { id: "add-food", name: "Add food to the fridge", isBuilt: true, steps: ["Open Fridge & house", "Fill in the item", "See it in the fridge", "See it on the home page to use soon"] , agent: { tools: ["add_item", "add_items", "what_needs_attention"], test: "an_agent_can_add_food_to_the_fridge" } },
  { id: "use-one", name: "Use one of something", isBuilt: true, steps: ["See the eggs in the fridge", "Use one egg"] , agent: { tools: ["change_amount", "list_inventory"], test: "an_agent_can_use_one_of_something" } },
  { id: "empty-pantry", name: "Look in an empty pantry", isBuilt: true, steps: ["Open Fridge & house", "Open the pantry", "See what to tell your agent"] , agent: { tools: ["list_inventory"], test: "an_agent_can_look_in_an_empty_pantry" } },
  { id: "undo-out-of-order", name: "Undo an older change", isBuilt: true, steps: ["Use two eggs, one at a time", "Undo the first one on the home page", "See why it can’t be undone yet"] , agent: { tools: ["change_amount", "recent_changes", "undo_change"], test: "an_agent_is_told_why_an_older_change_cannot_be_undone_yet" } },
  { id: "invite-someone", name: "Invite someone", isBuilt: true, steps: ["Open People & agents", "Type their name and invite", "Hand over their key"] , agent: { tools: ["invite_person", "list_people"], test: "an_agent_can_invite_someone_and_their_key_works" } },
  { id: "connect-claude", name: "Connect Claude Code", isBuilt: true, steps: ["Open People & agents", "Find the Claude Code command"] , agent: { humanOnly: "Connecting an agent happens in the agent’s own settings, by the person." } },
  { id: "hear-from-an-agent", name: "Hear from an agent", isBuilt: true, steps: ["An agent sends a note and a change", "Read the note on the home page", "Undo the agent’s change"] , agent: { tools: ["post_conversation_note", "read_inbox", "undo_change"], test: "an_agent_can_read_the_inbox_it_posted_to" } },
  { id: "connect-grok", name: "Connect Grok", isBuilt: true, steps: ["Without a public address", "Address opening", "Address ready, hidden", "Show the address", "Copy the address", "Address stopped"] , agent: { humanOnly: "Connecting an agent happens in the agent’s own settings, by the person." } },
  { id: "coordinate-stopped", name: "When Coordinate stops", isBuilt: true, steps: ["Coordinate stops while the page is open", "Move to another page", "See that Coordinate has stopped"] , agent: { humanOnly: "When Coordinate stops, the agent’s own app reports that it can’t connect." } },
  { id: "send-feedback", name: "Send feedback", isBuilt: true, steps: ["Open Send feedback", "Pick a kind and write", "See it saved and listed", "Delete it"] , agent: { tools: ["send_feedback", "list_my_feedback", "delete_feedback"], test: "an_agent_can_send_list_and_delete_feedback" } },
  { id: "feedback-problems", name: "Feedback that can’t be sent", isBuilt: true, steps: ["Press Send with nothing written", "See that words are needed", "Send while Coordinate is stopped", "See your words kept"] , agent: { tools: ["send_feedback"], test: "an_agent_sending_blank_feedback_is_told_words_are_needed" } },
  { id: "sign-up", name: "Sign up", isBuilt: false, steps: ["Make your account", "Save your recovery code", "Choose where you live"] , agent: { humanOnly: "Passwords and recovery codes never go through an agent." } },
  { id: "sign-in", name: "Sign in", isBuilt: false, steps: ["Sign in", "Wrong email or password", "Too many tries", "Signed out"] , agent: { humanOnly: "Passwords and recovery codes never go through an agent." } },
  { id: "reset-password", name: "Reset password", isBuilt: false, steps: ["Open Forgot password", "Wrong recovery code", "Reset with your recovery code", "Save your new recovery code"] , agent: { humanOnly: "Passwords and recovery codes never go through an agent." } },
  { id: "start-a-household", name: "Start a household", isBuilt: false, steps: ["Choose Start", "Name your household", "Share the join code", "Land in your household"] , agent: { humanOnly: "An agent key belongs to one household, so a new household is started by the person." } },
  { id: "join-with-a-code", name: "Join with a code", isBuilt: false, steps: ["Choose Join", "Type the code", "Wrong or old code", "You’re in"] , agent: { humanOnly: "Join codes are typed by the person joining, never relayed by an agent." } },
  { id: "manage-household", name: "Manage household", isBuilt: false, steps: ["See who’s in your household", "Remove someone", "Make a new join code", "Switch household"] , agent: { tools: ["list_people", "remove_person", "new_join_code"], test: "an_agent_can_manage_a_household" } },
  { id: "leave-household", name: "Leave household", isBuilt: false, steps: ["Open your household as a member", "Confirm you’re leaving", "Last owner hands over first", "Removed while away"] , agent: { tools: ["leave_household"], test: "an_agent_can_leave_a_household" } },
];

export function flowById(flowId: string): UserFlow {
  const flow = USER_FLOWS.find((candidate) => candidate.id === flowId);
  if (!flow) throw new Error(`No flow called ${flowId} in the catalogue`);
  return flow;
}

export function stepTitle(flow: UserFlow, stepNumber: number): string {
  return `${flow.name} ${stepNumber} · ${flow.steps[stepNumber - 1]}`;
}
