import { useState } from "react";
import { useCelebrations } from "../motion/CelebrationProvider";
import { FEEDBACK_PLACE, NOTIFICATIONS_PLACE, YOUR_ACCOUNT_SECTION } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";
import { Button } from "../ui/Button";
import { CloseIcon } from "../ui/Icons";
import { Switch } from "../ui/Switch";
import { useHousehold } from "./householdContext";
import type { AccountSheetProps } from "./shell.types";

function SoundSwitch() {
  const { sounds } = useCelebrations();
  const [isOn, setIsOn] = useState(!sounds.isMuted());
  const change = (next: boolean) => {
    sounds.setMuted(!next);
    setIsOn(next);
    if (next) sounds.play("chime");
  };
  return (
    <div className="sheet-link sound-setting">
      <span>Sounds <span className="muted">Little pops and cheers</span></span>
      <Switch label="Sounds" isOn={isOn} onChange={change} />
    </div>
  );
}

export function AccountSheet({ onClose, onSwitch, onChooseAnother }: AccountSheetProps) {
  const { overview, current, onSignOut } = useHousehold();
  return (
    <>
      <button type="button" className="sheet-backdrop" aria-hidden="true" tabIndex={-1} onClick={onClose} />
      <section role="dialog" aria-label={overview.name} className="sheet account-sheet">
        <div className="sheet-head">
          <div>
            <h2 className="sheet-title">{overview.name}</h2>
            <div className="muted">{overview.email}</div>
          </div>
          <Button aria-label="Close" className="round-button" onClick={onClose}><CloseIcon /></Button>
        </div>
        <div className="label only-phone">Household</div>
        <div className="sheet-list only-phone">
          {overview.households.map((summary) => (
            <button key={summary.id} type="button" className="sheet-choice" aria-current={summary.id === current.id} onClick={() => onSwitch(summary.id)}>
              {summary.name} <span className="muted">{summary.role}{summary.id === current.id ? " ✓" : ""}</span>
            </button>
          ))}
          <Button isPill onClick={onChooseAnother}>+ Start or join another</Button>
        </div>
        <div className="sheet-list">
          <PlaceLink path={NOTIFICATIONS_PLACE.path} className="sheet-link" onFollow={onClose}>Notifications <span className="muted">Pings, reminders, quiet overnight</span></PlaceLink>
          <PlaceLink path={FEEDBACK_PLACE.path} className="sheet-link" onFollow={onClose}>Send feedback <span className="muted">Ideas, problems, praise</span></PlaceLink>
          <PlaceLink path={`/people#${YOUR_ACCOUNT_SECTION}`} className="sheet-link" onFollow={onClose}>Your account <span className="muted">Password, devices, delete</span></PlaceLink>
          <SoundSwitch />
        </div>
        <Button isPill onClick={onSignOut}>Sign out</Button>
      </section>
    </>
  );
}
