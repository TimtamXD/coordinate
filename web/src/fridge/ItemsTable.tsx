import type { ItemView, Member } from "../api/household.types";
import { Button } from "../ui/Button";
import { Chip } from "../ui/Chip";
import { amountLabel, dueLabel } from "./fridgeLabels";

const FRESHNESS_TONES: Record<string, string> = { expired: "salmon", use_soon: "butter", fine: "mint", no_date: "stone" };

interface ItemsTableProps {
  items: ItemView[];
  members: Member[];
  today: string;
  onChangeAmount: (item: ItemView, change: number) => void;
}

export function ItemsTable({ items, members, today, onChangeAmount }: ItemsTableProps) {
  const nameOf = (memberId: string) => members.find((member) => member.id === memberId)?.name ?? "";
  return (
    <div className="table-box">
      <table className="table">
        <thead>
          <tr className="label"><th>Item</th><th>How much</th><th>Use by</th><th>Added by</th><th className="amount-buttons">Amount</th></tr>
        </thead>
        <tbody>
          {items.map((item) => (
            <tr key={item.id}>
              <td>{item.name}</td>
              <td className="mono">{amountLabel(item)}{item.is_running_low && " · running low"}</td>
              <td><Chip text={dueLabel(item, today)} tone={FRESHNESS_TONES[item.freshness]} /></td>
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
