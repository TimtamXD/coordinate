import { useState } from "react";
import type { HouseholdSummary } from "../api/account.types";
import { HouseIcon } from "../ui/Icons";

interface HouseholdSwitcherProps {
  households: HouseholdSummary[];
  current: HouseholdSummary;
  onSwitch: (householdId: string) => void;
  onChooseAnother: () => void;
}

export function HouseholdSwitcher({ households, current, onSwitch, onChooseAnother }: HouseholdSwitcherProps) {
  const [isOpen, setIsOpen] = useState(false);
  return (
    <div className="switcher">
      <button type="button" className="sidebar-home" aria-label="Switch household" aria-expanded={isOpen} onClick={() => setIsOpen(!isOpen)}>
        <span className="chip tone-salmon"><HouseIcon /></span>
        {current.name} ▾
      </button>
      {isOpen && (
        <div role="menu" className="card switcher-menu">
          {households.map((summary) => (
            <button key={summary.id} type="button" role="menuitem" className="sidebar-link" onClick={() => onSwitch(summary.id)}>
              {summary.id === current.id ? "✓ " : ""}{summary.name} <span className="muted">{summary.role}</span>
            </button>
          ))}
          <button type="button" className="sidebar-link" onClick={onChooseAnother}>+ Start or join another</button>
        </div>
      )}
    </div>
  );
}
