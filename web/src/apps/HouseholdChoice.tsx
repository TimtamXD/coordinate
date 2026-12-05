import type { HouseholdSummary } from "../api/account.types";

interface HouseholdChoiceProps {
  households: HouseholdSummary[];
  chosenId: string;
  onChoose: (householdId: string) => void;
}

export function HouseholdChoice({ households, chosenId, onChoose }: HouseholdChoiceProps) {
  if (households.length === 1) return <p>Only in <strong>{households[0].name}</strong>. Connect again for another household.</p>;
  return (
    <label className="field">
      Household
      <select className="input" value={chosenId} onChange={(event) => onChoose(event.target.value)}>
        {households.map((household) => <option key={household.id} value={household.id}>{household.name}</option>)}
      </select>
    </label>
  );
}
