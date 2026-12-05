import type { ItemView, Member } from "../api/household.types";
import { Button } from "../ui/Button";
import { Chip } from "../ui/Chip";
import { amountLabel, dueLabel, freshnessTone } from "./fridgeLabels";

interface ItemsTableProps {
  items: ItemView[];
  members: Member[];
  today: string;
  onChangeAmount: (item: ItemView, change: number) => void;
}

export function ItemsTable({ items, members, today, onChangeAmount }: ItemsTableProps) {
  const nameOf = (memberId: string) => members.find((member) => member.id === memberId)?.name ?? "";
  return (
    <div className="table-box only-wide">
      <table className="table">
        <thead>
          <tr className="label"><th>Item</th><th>How much</th><th>Use by</th><th>Added by</th><th className="amount-buttons">Amount</th></tr>
        </thead>
        <tbody>
          {items.map((item) => (
            <tr key={item.id}>
              <td>{item.name}</td>
              <td className="mono"><span key={amountLabel(item)} className="amount-jiggle">{amountLabel(item)}</span>{item.is_running_low && " · running low"}</td>
              <td><Chip text={dueLabel(item, today)} tone={freshnessTone(item)} /></td>
              <td className="muted">{nameOf(item.added_by)}</td>
              <td className="amount-buttons">
                <Button aria-label={`One less ${item.name}`} onClick={() => onChangeAmount(item, -1)}>−</Button>{" "}
                <Button aria-label={`One more ${item.name}`} onClick={() => onChangeAmount(item, 1)}>+</Button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
