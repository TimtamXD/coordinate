import { Button } from "../ui/Button";
import { charactersLeftNote, LONGEST_FEEDBACK_CHARACTERS } from "./feedbackWording";
import { KindChoices } from "./KindChoices";
import { useFeedbackSending } from "./useFeedbackSending";

export function FeedbackForm({ onSent }: { onSent: () => void }) {
  const sending = useFeedbackSending(onSent);
  const countdown = charactersLeftNote(sending.message.length);
  return (
    <form className="panel panel-pink feedback-form" aria-label="Send feedback" onSubmit={sending.send} noValidate>
      <h2 className="panel-title">Tell us how Coordinate is going</h2>
      <KindChoices chosen={sending.kind} onChoose={sending.setKind} />
      <label className="field field-strong">
        Your feedback
        <textarea
          ref={sending.messageBox}
          className="input textarea"
          rows={4}
          maxLength={LONGEST_FEEDBACK_CHARACTERS}
          value={sending.message}
          onChange={(event) => sending.setMessage(event.target.value)}
          aria-invalid={sending.problem ? "true" : "false"}
          aria-describedby="feedback-count feedback-problem"
        />
      </label>
      <span id="feedback-count" className="mono muted feedback-count" aria-live="polite">
        {countdown ?? `${sending.message.length.toLocaleString("en-AU")} / 2,000`}
      </span>
      {sending.problem && <p id="feedback-problem" role="alert" className="note note-problem">{sending.problem}</p>}
      <div className="toolbar">
        <Button type="submit" isStrong disabled={sending.isSending}>{sending.isSending ? "Sending…" : "Send feedback"}</Button>
        <span className="muted">Saved in this home only. Only you can see it here.</span>
      </div>
      <p role="status" className="feedback-status">{sending.status}</p>
    </form>
  );
}
