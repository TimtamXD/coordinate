import type { Member } from "../api/household.types";
import { Button } from "../ui/Button";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { EmptyNote } from "../ui/Note";
import { useQuickAdd } from "./QuickAddProvider";

interface PingSomeoneChoiceProps {
  others: Member[];
  onPick: (person: Member) => void;
}

export function PingSomeoneChoice({ others, onPick }: PingSomeoneChoiceProps) {
  const quickAdd = useQuickAdd();
  const pick = (personId: string) => {
    const person = others.find((other) => other.id === personId);
    if (person) onPick(person);
  };
  return (
    <div className="quick-add-form">
      {others.length === 0 ? (
        <EmptyNote>Nobody else to ping yet. Invite the people you live with on People.</EmptyNote>
      ) : (
        <ChoiceGroup label="Who to ping" choices={others.map((person) => ({ value: person.id, label: person.name }))} chosen={null} onChoose={pick} />
      )}
      <span className="muted">Next you write the ping, the same as Ping on People.</span>
      <div className="form-actions">
        <Button onClick={quickAdd.close}>Close</Button>
      </div>
    </div>
  );
}
