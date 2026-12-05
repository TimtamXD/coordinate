import { useState } from "react";
import { useHousehold } from "./householdContext";
import { AccountSheet } from "./AccountSheet";
import type { AccountButtonProps } from "./shell.types";

export function AccountButton({ className, showsName, onSwitch, onChooseAnother }: AccountButtonProps) {
  const { overview } = useHousehold();
  const [isOpen, setIsOpen] = useState(false);
  return (
    <div className={className}>
      <button type="button" className="account-button" aria-label="Your account and household" aria-expanded={isOpen} onClick={() => setIsOpen(!isOpen)}>
        <span className="avatar tone-sky" aria-hidden="true">{overview.name.slice(0, 1)}</span>
        {showsName && <span aria-hidden="true">{overview.name}</span>}
      </button>
      {isOpen && <AccountSheet onClose={() => setIsOpen(false)} onSwitch={onSwitch} onChooseAnother={onChooseAnother} />}
    </div>
  );
}
