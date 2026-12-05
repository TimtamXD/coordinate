import type { ItemView, Member } from "../api/household.types";
import { Button } from "../ui/Button";
import { Chip } from "../ui/Chip";
import { amountLabel, dueLabel, freshnessTone } from "./fridgeLabels";
import type { ItemRowsProps } from "./itemRows.types";

function ItemRow({ item, addedBy, today, onChangeAmount }: { item: ItemView; addedBy: string; today: string; onChangeAmount: ItemRowsProps["onChangeAmount"] }) {
  return (
    <li className="item-row" data-used-up={item.quantity <= 0 ? "" : undefined}>
      <div className="item-row-text">
        <strong>{item.name}</strong>
        <span className="muted">
          <span key={amountLabel(item)} className="amount-jiggle">{amountLabel(item)}</span>{item.is_running_low && " · running low"} · <Chip text={dueLabel(item, today)} tone={freshnessTone(item)} /> · {addedBy}
        </span>
      </div>
      <div className="amount-pair">
        <Button aria-label={`One less ${item.name}`} className="round-button" onClick={() => onChangeAmount(item, -1)}>−</Button>
        <Button aria-label={`One more ${item.name}`} className="round-button" onClick={() => onChangeAmount(item, 1)}>+</Button>
      </div>
    </li>
  );
}

export function ItemRows({ placeName, items, members, today, onChangeAmount }: ItemRowsProps) {
  const nameOf = (memberId: string) => members.find((member: Member) => member.id === memberId)?.name ?? "";
  return (
    <ul aria-label={placeName} className="item-rows only-phone">
      {items.map((item) => <ItemRow key={item.id} item={item} addedBy={nameOf(item.added_by)} today={today} onChangeAmount={onChangeAmount} />)}
    </ul>
  );
}
