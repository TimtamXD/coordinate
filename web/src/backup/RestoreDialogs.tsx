import type { RestoreSummary } from "../api/backup.types";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Row } from "../ui/Row";
import { clockTime } from "../time/formatting";
import { addsLine, shortDate, thingsCount, totalOf } from "./backupWording";

function madeOn(summary: RestoreSummary): string {
  return `${shortDate(summary.made_at)} ${summary.made_at.slice(0, 4)} at ${clockTime(summary.made_at)}`;
}

function nobodyAssigned(people: string[]): string {
  if (people.length === 0) return "";
  return ` Chores for ${people.join(" and ")} will have no one assigned, because they aren't in this household.`;
}

interface PreviewProps {
  summary: RestoreSummary;
  onConfirm: () => void;
  onCancel: () => void;
}

export function RestorePreview({ summary, onConfirm, onCancel }: PreviewProps) {
  const adding = thingsCount(totalOf(summary.adds));
  const alreadyHere = totalOf(summary.already_here);
  return (
    <Dialog title="Restore from this backup?">
      <p>From {summary.from_household}, backed up {madeOn(summary)}.</p>
      <Row>
        <strong>Adds {adding}</strong> · {addsLine(summary.adds)}
      </Row>
      {alreadyHere > 0 && (
        <Row>
          <strong>Already here, left as they are</strong> · {addsLine(summary.already_here)}
        </Row>
      )}
      <p className="muted">Nothing here is deleted or changed. What comes back is added under your name.{nobodyAssigned(summary.people_not_here)}</p>
      <div className="toolbar">
        <Button isStrong onClick={onConfirm}>Restore {adding}</Button>
        <Button onClick={onCancel}>Cancel</Button>
      </div>
    </Dialog>
  );
}

export function NothingToAdd({ summary, onDone }: { summary: RestoreSummary; onDone: () => void }) {
  return (
    <Dialog title="Nothing to add">
      <p>Everything in the {shortDate(summary.made_at)} backup is already here: {addsLine(summary.already_here)}.</p>
      <div className="toolbar">
        <Button isStrong onClick={onDone}>OK</Button>
      </div>
    </Dialog>
  );
}
