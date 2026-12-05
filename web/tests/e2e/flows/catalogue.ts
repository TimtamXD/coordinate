import type { UserFlow } from "./catalogue.types";

export const USER_FLOWS: UserFlow[] = [
  { id: "set-up-a-home", name: "Set up a new home", isBuilt: true, steps: ["Open Coordinate for the first time", "Name your home and yourself", "Land on your empty home page"] },
  { id: "setup-needs-your-name", name: "Set up without your name", isBuilt: true, steps: ["Leave your name empty and press Start", "See that your name is needed"] },
  { id: "plan-a-chore", name: "Plan a chore", isBuilt: true, steps: ["Open Chores", "Open the new chore form", "Fill in the chore", "See it on this week", "See it on the home page"] },
  { id: "chore-for-later", name: "Save a chore for later", isBuilt: true, steps: ["Add a chore with no time", "Find it in Not planned yet"] },
  { id: "tick-off-and-undo", name: "Tick off a chore", isBuilt: true, steps: ["See today’s chore on the home page", "Tick it off", "Undo it"] },
  { id: "add-food", name: "Add food to the fridge", isBuilt: true, steps: ["Open Fridge & house", "Fill in the item", "See it in the fridge", "See it on the home page to use soon"] },
  { id: "use-one", name: "Use one of something", isBuilt: true, steps: ["See the eggs in the fridge", "Use one egg"] },
  { id: "empty-pantry", name: "Look in an empty pantry", isBuilt: true, steps: ["Open Fridge & house", "Open the pantry", "See what to tell your agent"] },
  { id: "undo-out-of-order", name: "Undo an older change", isBuilt: true, steps: ["Use two eggs, one at a time", "Undo the first one on the home page", "See why it can’t be undone yet"] },
  { id: "invite-someone", name: "Invite someone", isBuilt: true, steps: ["Open People & agents", "Type their name and invite", "Hand over their key"] },
  { id: "connect-claude", name: "Connect Claude Code", isBuilt: true, steps: ["Open People & agents", "Find the Claude Code command"] },
  { id: "hear-from-an-agent", name: "Hear from an agent", isBuilt: true, steps: ["An agent sends a note and a change", "Read the note on the home page", "Undo the agent’s change"] },
  { id: "connect-grok", name: "Connect Grok", isBuilt: true, steps: ["Without a public address", "Address opening", "Address ready, hidden", "Show the address", "Copy the address", "Address stopped"] },
  { id: "coordinate-stopped", name: "When Coordinate stops", isBuilt: true, steps: ["Coordinate stops while the page is open", "Move to another page", "See that Coordinate has stopped"] },
  { id: "send-feedback", name: "Send feedback", isBuilt: true, steps: ["Open Send feedback", "Pick a kind and write", "See it saved and listed", "Delete it"] },
  { id: "feedback-problems", name: "Feedback that can’t be sent", isBuilt: true, steps: ["Press Send with nothing written", "See that words are needed", "Send while Coordinate is stopped", "See your words kept"] },
  { id: "sign-up", name: "Sign up", isBuilt: false, steps: ["Make your account", "Save your recovery code", "Choose where you live"] },
  { id: "sign-in", name: "Sign in", isBuilt: false, steps: ["Sign in", "Wrong email or password", "Too many tries", "Signed out"] },
  { id: "reset-password", name: "Reset password", isBuilt: false, steps: ["Open Forgot password", "Wrong recovery code", "Reset with your recovery code", "Save your new recovery code"] },
  { id: "start-a-household", name: "Start a household", isBuilt: false, steps: ["Choose Start", "Name your household", "Share the join code", "Land in your household"] },
  { id: "join-with-a-code", name: "Join with a code", isBuilt: false, steps: ["Choose Join", "Type the code", "Wrong or old code", "You’re in"] },
  { id: "manage-household", name: "Manage household", isBuilt: false, steps: ["See who’s in your household", "Remove someone", "Make a new join code", "Switch household"] },
  { id: "leave-household", name: "Leave household", isBuilt: false, steps: ["Open your household as a member", "Confirm you’re leaving", "Last owner hands over first", "Removed while away"] },
];

export function flowById(flowId: string): UserFlow {
  const flow = USER_FLOWS.find((candidate) => candidate.id === flowId);
  if (!flow) throw new Error(`No flow called ${flowId} in the catalogue`);
  return flow;
}

export function stepTitle(flow: UserFlow, stepNumber: number): string {
  return `${flow.name} ${stepNumber} · ${flow.steps[stepNumber - 1]}`;
}
