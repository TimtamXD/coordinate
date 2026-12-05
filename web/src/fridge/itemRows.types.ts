import type { ItemView, Member } from "../api/household.types";

export interface ItemRowsProps {
  placeName: string;
  items: ItemView[];
  members: Member[];
  today: string;
  onChangeAmount: (item: ItemView, change: number) => void;
}
