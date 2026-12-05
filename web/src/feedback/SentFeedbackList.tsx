import { feedbackApi } from "../api/feedback";
import { Chip } from "../ui/Chip";
import { Button } from "../ui/Button";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import type { SentFeedback } from "./feedback.types";
import { feedbackKindChoice, sentAtLabel } from "./feedbackWording";

function SentFeedbackRow({ feedback, onDeleted }: { feedback: SentFeedback; onDeleted: () => void }) {
  const choice = feedbackKindChoice(feedback.kind);
  const remove = async () => {
    await feedbackApi.remove(feedback.id).catch(() => undefined);
    onDeleted();
  };
  return (
    <div className="card">
      <span className="toolbar">
        <Chip text={choice.label} tone={choice.tone} />
        <span className="mono muted">{sentAtLabel(feedback.sent_at)}</span>
      </span>
      <span className="feedback-words">{feedback.message}</span>
      <Button className="feedback-delete" aria-label="Delete this feedback" onClick={remove}>Delete</Button>
    </div>
  );
}

export function SentFeedbackList({ sent, onChanged }: { sent: SentFeedback[]; onChanged: () => void }) {
  return (
    <Panel title="What you’ve sent" tone="blue" count={sent.length}>
      {sent.length === 0 && <EmptyNote>Nothing sent yet. Ideas, bugs and praise all help. Please leave out passwords, keys and other people’s private details.</EmptyNote>}
      {sent.map((feedback) => <SentFeedbackRow key={feedback.id} feedback={feedback} onDeleted={onChanged} />)}
    </Panel>
  );
}
