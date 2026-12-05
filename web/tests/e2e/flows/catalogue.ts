import type { UserFlow } from "./catalogue.types";

export const USER_FLOWS: UserFlow[] = [
  { id: "plan-a-chore", name: "Plan a chore", isBuilt: true, steps: ["Open Chores", "Open the new chore form", "Fill in the chore", "See it on this week", "See it on the home page"] , agent: { tools: ["add_chore", "list_chores"], test: "an_agent_can_plan_a_chore" } },
  { id: "chore-for-later", name: "Save a chore for later", isBuilt: true, steps: ["Add a chore with no time", "Find it in Not planned yet"] , agent: { tools: ["add_chore", "list_chores"], test: "an_agent_can_save_a_chore_for_later" } },
  { id: "tick-off-and-undo", name: "Tick off a chore", isBuilt: true, steps: ["See today’s chore on the home page", "Tick it off", "Undo it"] , agent: { tools: ["tick_off_chore", "recent_changes", "undo_change"], test: "an_agent_can_tick_off_a_chore_and_undo_it" } },
  { id: "add-food", name: "Add food to the fridge", isBuilt: true, steps: ["Open Fridge & house", "Fill in the item", "See it in the fridge", "See it on the home page to use soon"] , agent: { tools: ["add_item", "add_items", "what_needs_attention"], test: "an_agent_can_add_food_to_the_fridge" } },
  { id: "use-one", name: "Use one of something", isBuilt: true, steps: ["See the eggs in the fridge", "Use one egg"] , agent: { tools: ["change_amount", "list_inventory"], test: "an_agent_can_use_one_of_something" } },
  { id: "empty-pantry", name: "Look in an empty pantry", isBuilt: true, steps: ["Open Fridge & house", "Open the pantry", "See what to tell your agent"] , agent: { tools: ["list_inventory"], test: "an_agent_can_look_in_an_empty_pantry" } },
  { id: "undo-out-of-order", name: "Undo an older change", isBuilt: true, steps: ["Use two eggs, one at a time", "Undo the first one on the home page", "See why it can’t be undone yet"] , agent: { tools: ["change_amount", "recent_changes", "undo_change"], test: "an_agent_is_told_why_an_older_change_cannot_be_undone_yet" } },
  { id: "connect-claude", name: "Connect Claude Code", isBuilt: true, steps: ["Open People & agents", "Find the Claude Code command"] , agent: { humanOnly: "Connecting an agent happens in the agent’s own settings, by the person." } },
  { id: "connect-an-ai-app", name: "Connect an AI app", isBuilt: true, steps: ["See the address to paste", "The AI app asks you to sign in", "Allow it", "See it in AI agents"] , agent: { humanOnly: "Connecting happens in the AI app, by the person, who signs in to allow it." } },
  { id: "name-your-agents", name: "Name your agents", isBuilt: true, steps: ["See your agents", "Rename one", "A blank name is refused", "See the new name on past changes"] , agent: { tools: ["list_agents", "rename_agent"], test: "an_agent_can_list_the_household_s_agents_and_rename_itself" } },
  { id: "hear-from-an-agent", name: "Hear from an agent", isBuilt: true, steps: ["An agent sends a note and a change", "Read the note on the home page", "Undo the agent’s change"] , agent: { tools: ["post_conversation_note", "read_inbox", "undo_change"], test: "an_agent_can_read_the_inbox_it_posted_to" } },
  { id: "connect-grok", name: "Connect Grok", isBuilt: true, steps: ["Without a public address", "Address opening", "Address ready, hidden", "Show the address", "Copy the address", "Address stopped"] , agent: { humanOnly: "Connecting an agent happens in the agent’s own settings, by the person." } },
  { id: "coordinate-stopped", name: "When Coordinate stops", isBuilt: true, steps: ["Coordinate stops while the page is open", "Move to another page", "See that Coordinate has stopped"] , agent: { humanOnly: "When Coordinate stops, the agent’s own app reports that it can’t connect." } },
  { id: "send-feedback", name: "Send feedback", isBuilt: true, steps: ["Open Send feedback", "Pick a kind and write", "See it saved and listed", "Delete it"] , agent: { tools: ["send_feedback", "list_my_feedback", "delete_feedback"], test: "an_agent_can_send_list_and_delete_feedback" } },
  { id: "feedback-problems", name: "Feedback that can’t be sent", isBuilt: true, steps: ["Press Send with nothing written", "See that words are needed", "Send while Coordinate is stopped", "See your words kept"] , agent: { tools: ["send_feedback"], test: "an_agent_sending_blank_feedback_is_told_words_are_needed" } },
  { id: "sign-up", name: "Sign up", isBuilt: true, steps: ["Make your account", "Save your recovery code", "Choose where you live"] , agent: { humanOnly: "Passwords and recovery codes never go through an agent." } },
  { id: "get-set-up", name: "Get set up in one go", isBuilt: true, steps: ["Make your account and household", "Save your recovery code", "Connect your AI", "Invite the people you live with", "Land in your household"] , agent: { humanOnly: "Passwords and recovery codes never go through an agent; agents start households with start_household." } },
  { id: "sign-in", name: "Sign in", isBuilt: true, steps: ["Sign in", "Signed out", "Wrong email or password", "Too many tries"] , agent: { humanOnly: "Passwords and recovery codes never go through an agent." } },
  { id: "reset-password", name: "Reset password", isBuilt: true, steps: ["Open Forgot password", "Wrong recovery code", "Reset with your recovery code", "Save your new recovery code"] , agent: { humanOnly: "Passwords and recovery codes never go through an agent." } },
  { id: "start-a-household", name: "Start a household", isBuilt: true, steps: ["Choose Start", "Name your household", "Share the join code", "Land in your household"] , agent: { tools: ["start_household"], test: "an_agent_can_start_a_household" } },
  { id: "join-with-a-code", name: "Join with a code", isBuilt: true, steps: ["Choose Join", "Type the code", "Wrong or old code", "You’re in"] , agent: { tools: ["join_household"], test: "an_agent_can_join_with_a_code" } },
  { id: "invite-with-a-link", name: "Invite with a link", isBuilt: true, steps: ["Tap Invite someone", "Share the link", "Open the link and make your account", "Connect your AI, then land in the household", "Already signed in: join in one tap", "Add the link to an AI app and allow it", "A link that stopped working"], agent: { tools: ["invite_link", "join_household"], test: "an_agent_can_invite_and_join_with_a_link" } },
  { id: "manage-household", name: "Manage household", isBuilt: true, steps: ["See who’s in your household", "Remove someone", "Make a new join code", "Switch household"] , agent: { tools: ["household_overview", "remove_person", "make_join_code", "list_my_households"], test: "an_agent_can_manage_a_household" } },
  { id: "leave-household", name: "Leave household", isBuilt: true, steps: ["Open your household as a member", "Confirm you’re leaving", "Last owner hands over first", "Removed while away"] , agent: { tools: ["leave_household"], test: "an_agent_can_leave_a_household" } },
  { id: "ping-someone", name: "Ping someone", isBuilt: true, steps: ["Open Ping on People", "Write the ping", "See it sent", "Sam sees it on Today", "Sam taps Got it"] , agent: { tools: ["ping_someone", "list_pings", "mark_ping_read"], test: "an_agent_can_ping_someone_by_name" } },
  { id: "ping-later", name: "Ping later (a reminder)", isBuilt: true, steps: ["Choose Later", "Pick a time and set it", "See it in Coming up", "Cancel it and undo"] , agent: { tools: ["set_reminder", "list_reminders", "cancel_reminder", "restore_reminder"], test: "an_agent_can_set_list_and_cancel_a_reminder" } },
  { id: "too-many-pings", name: "Pings that can’t be sent", isBuilt: true, steps: ["A blank ping, then three pings", "The fourth waits kindly"] , agent: { tools: ["ping_someone"], test: "an_agents_pings_count_towards_its_persons_limit" } },
  { id: "turn-on-notifications", name: "Turn on notifications", isBuilt: true, steps: ["See the invite on Today", "Turn on banners", "Open Notifications", "Choose what reaches you"] , agent: { tools: ["notification_settings", "change_notification_settings"], test: "an_agent_can_read_and_change_its_persons_notification_settings" } },
];

export function flowById(flowId: string): UserFlow {
  const flow = USER_FLOWS.find((candidate) => candidate.id === flowId);
  if (!flow) throw new Error(`No flow called ${flowId} in the catalogue`);
  return flow;
}

export function stepTitle(flow: UserFlow, stepNumber: number): string {
  return `${flow.name} ${stepNumber} · ${flow.steps[stepNumber - 1]}`;
}
