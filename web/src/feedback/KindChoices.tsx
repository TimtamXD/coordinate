import { toneClass } from "../ui/tones";
import type { FeedbackKind } from "./feedback.types";
import { FEEDBACK_KINDS } from "./feedbackWording";

export function KindChoices({ chosen, onChoose }: { chosen: FeedbackKind; onChoose: (kind: FeedbackKind) => void }) {
  return (
    <fieldset className="kind-choices">
      <legend className="field-legend">What kind?</legend>
      {FEEDBACK_KINDS.map((choice) => (
        <label key={choice.value} className={`kind-choice ${choice.value === chosen ? toneClass(choice.tone) : ""}`}>
          <input type="radio" name="kind" value={choice.value} checked={choice.value === chosen} onChange={() => onChoose(choice.value)} />
          {choice.label}
        </label>
      ))}
    </fieldset>
  );
}
