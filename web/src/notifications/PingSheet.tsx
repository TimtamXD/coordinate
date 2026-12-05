import { Button } from "../ui/Button";
import { ProblemNote } from "../ui/Note";
import { characterCount, LONGEST_PING_CHARACTERS, QUICK_PINGS } from "./pingWording";
import type { PingTarget, PingTiming } from "./pingSheet.types";
import { usePingSending } from "./usePingSending";

interface PingSheetProps {
  target: PingTarget;
  onClose: () => void;
}

const TIMINGS: { value: PingTiming; label: string }[] = [
  { value: "now", label: "Now" },
  { value: "later", label: "Later" },
];

function sheetTitle(target: PingTarget, timing: PingTiming): string {
  if (target.isYou) return "Remind yourself";
  return timing === "now" ? `Ping ${target.person.name}` : `Ping ${target.person.name} later`;
}

export function PingSheet({ target, onClose }: PingSheetProps) {
  const sending = usePingSending(target, onClose);
  const { message, setMessage, timing, setTiming, when, setWhen, problem, isSending, send } = sending;
  const sendLabel = timing === "now" ? "Send ping" : "Set reminder";
  return (
    <>
      <button type="button" className="sheet-backdrop sheet-dim" aria-hidden="true" tabIndex={-1} onClick={onClose} />
      <form role="dialog" aria-label={sheetTitle(target, timing)} className="ping-sheet" onSubmit={send} noValidate>
        <h2 className="sheet-title">{sheetTitle(target, timing)}</h2>
        <label className="field field-strong">
          What’s up?
          <textarea className="input textarea" rows={3} maxLength={LONGEST_PING_CHARACTERS} value={message} onChange={(event) => setMessage(event.target.value)} aria-invalid={problem ? "true" : "false"} />
        </label>
        <span className="mono muted">{target.isYou ? characterCount(message) : `${target.person.name} sees this on their lock screen. ${characterCount(message)}`}</span>
        {!target.isYou && (
          <div className="quick-pings">
            {QUICK_PINGS.map((quick) => <Button key={quick} onClick={() => setMessage(quick)}>{quick}</Button>)}
          </div>
        )}
        {!target.isYou && (
          <div role="group" aria-label="Now or later" className="segmented">
            {TIMINGS.map((choice) => <Button key={choice.value} aria-pressed={timing === choice.value} onClick={() => setTiming(choice.value)}>{choice.label}</Button>)}
          </div>
        )}
        {timing === "later" && (
          <label className="field">
            When
            <input className="input" type="datetime-local" value={when} onChange={(event) => setWhen(event.target.value)} />
          </label>
        )}
        {problem && <ProblemNote>{problem}</ProblemNote>}
        <div className="form-actions">
          <Button type="submit" isStrong disabled={isSending}>{isSending ? "Sending…" : sendLabel}</Button>
          <Button onClick={onClose}>Cancel</Button>
        </div>
      </form>
    </>
  );
}
