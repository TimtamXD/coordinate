import type { ItemView } from "../api/household.types";
import { amountLabel, dueLabel } from "../fridge/fridgeLabels";
import { PlaceLink } from "../navigation/PlaceLink";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";

export function UseSoon({ items, today }: { items: ItemView[]; today: string }) {
  return (
    <Panel title="Use soon" tone="cream" count={items.length} action={<PlaceLink path="/fridge" className="muted">Open the fridge</PlaceLink>}>
      {items.length === 0 && <EmptyNote>Nothing to use up or restock. Nice.</EmptyNote>}
      {items.map((item) => (
        <Row key={item.id} end={item.is_running_low ? "running low" : dueLabel(item, today)}>
          {item.name}, {amountLabel(item)}
        </Row>
      ))}
    </Panel>
  );
}
