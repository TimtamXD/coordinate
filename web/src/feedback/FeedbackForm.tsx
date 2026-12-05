import { useRef } from "react";
import { Button } from "../ui/Button";
import { charactersLeftNote, LONGEST_FEEDBACK_CHARACTERS } from "./feedbackWording";
import { KindChoices } from "./KindChoices";
import { useFeedbackSending } from "./useFeedbackSending";

export function FeedbackForm({ onSent }: { onSent: () => void }) {
  const messageBox = useRef<HTMLTextAreaElement>(null);
  const { kind, setKind, message, setMessage, status, problem, isSending, send } = useFeedbackSending(onSent, messageBox);
  const countdown = charactersLeftNote(message.length);
  return (
    <form className="panel panel-pink feedback-form" aria-label="Send feedback" onSubmit={send} noValidate>
      <h2 className="panel-title">Tell us how Coordinate is going</h2>
      <KindChoices chosen={kind} onChoose={setKind} />
      <label className="field field-strong">
        Your feedback
        <textarea
          ref={messageBox}
          className="input textarea"
          rows={4}
          maxLength={LONGEST_FEEDBACK_CHARACTERS}
          value={message}
          onChange={(event) => setMessage(event.target.value)}
          aria-invalid={problem ? "true" : "false"}
          aria-describedby="feedback-count feedback-problem"
        />
      </label>
      <span id="feedback-count" className="mono muted feedback-count" aria-live="polite">
        {countdown ?? `${message.length.toLocaleString("en-AU")} / 2,000`}
      </span>
      {problem && <p id="feedback-problem" role="alert" className="note note-problem">{problem}</p>}
      <div className="toolbar">
        <Button type="submit" isStrong disabled={isSending}>{isSending ? "Sending…" : "Send feedback"}</Button>
        <span className="muted">Saved in this home only. Only you can see it here.</span>
      </div>
      <p role="status" className="feedback-status">{status}</p>
    </form>
  );
}
