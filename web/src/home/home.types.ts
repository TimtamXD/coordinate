import type { ActivityEntry, Chore, ConversationNote, ItemView, Member, ShoppingEntry } from "../api/household.types";

export interface LoadedHome {
  members: Member[];
  todaysChores: Chore[];
  attention: ItemView[];
  shopping: ShoppingEntry[];
  notes: ConversationNote[];
  activity: ActivityEntry[];
}

export interface HomeData {
  today: string;
  loaded: LoadedHome | null;
  isLoading: boolean;
  reload: () => void;
}
