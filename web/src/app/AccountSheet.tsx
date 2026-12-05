import { billingIsOn, useBilling } from "../billing/useBilling";
import { BILLING_PLACE, FEEDBACK_PLACE, NOTIFICATIONS_PLACE, YOUR_ACCOUNT_SECTION } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";
import { Button } from "../ui/Button";
import { CloseIcon } from "../ui/Icons";
import { useHousehold } from "./householdContext";
import { GamesSwitch, SoundSwitch } from "./SettingSwitches";
import type { AccountSheetProps } from "./shell.types";

export function AccountSheet({ onClose, onSwitch, onChooseAnother }: AccountSheetProps) {
  const { overview, current, onSignOut } = useHousehold();
  const billing = useBilling();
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
          {billingIsOn(billing.value) && <PlaceLink path={BILLING_PLACE.path} className="sheet-link" onFollow={onClose}>Plan & billing <span className="muted">Your plan, paying, receipts</span></PlaceLink>}
          <PlaceLink path={FEEDBACK_PLACE.path} className="sheet-link" onFollow={onClose}>Send feedback <span className="muted">Ideas, problems, praise</span></PlaceLink>
          <PlaceLink path={`/people#${YOUR_ACCOUNT_SECTION}`} className="sheet-link" onFollow={onClose}>Your account <span className="muted">Password, devices, delete</span></PlaceLink>
          <SoundSwitch />
          <GamesSwitch />
        </div>
        <Button isPill onClick={onSignOut}>Sign out</Button>
      </section>
    </>
  );
}
