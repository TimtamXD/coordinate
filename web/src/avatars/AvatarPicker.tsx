import { useState } from "react";
import { Dialog } from "../ui/Dialog";
import { FormActions } from "../ui/FormActions";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { Avatar } from "./Avatar";
import type { AvatarPickerProps } from "./avatar.types";

export function AvatarPicker({ title, choices, current, onSave, onClose }: AvatarPickerProps) {
  const [chosen, setChosen] = useState(current);
  const { submit, problem } = useSubmit(async () => {
    await onSave(chosen);
    onClose();
  });
  return (
    <Dialog title={title}>
      <form onSubmit={submit}>
        <div className="avatar-choices" role="radiogroup" aria-label="Choose an avatar">
          {choices.map((look) => (
            <label key={look.avatar} className="avatar-choice">
              <input type="radio" name="avatar" value={look.avatar} checked={look.avatar === chosen} onChange={() => setChosen(look.avatar)} />
              <Avatar look={look} size="large" />
              {look.avatar}
            </label>
          ))}
        </div>
        {problem && <ProblemNote>{problem}</ProblemNote>}
        <FormActions submitLabel="Save" onCancel={onClose} />
      </form>
    </Dialog>
  );
}
