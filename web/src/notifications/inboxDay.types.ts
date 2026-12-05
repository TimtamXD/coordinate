import type { InboxItem } from "../api/notifications.types";

export interface InboxDay {
  title: string;
  items: InboxItem[];
}
