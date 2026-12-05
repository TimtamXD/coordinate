import { useState, type FormEvent } from "react";
import { household } from "../api/household";
import type { Cadence, ChoreDraft, Member } from "../api/household.types";
import { ApiProblem } from "../api/problems";
import { FormActions } from "../ui/FormActions";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";

const CADENCES: { value: Cadence; label: string }[] = [
  { value: "once", label: "Just once" },
  { value: "daily", label: "Every day" },
  { value: "weekly", label: "Every week" },
  { value: "fortnightly", label: "Every 2 weeks" },
  { value: "monthly", label: "Every month" },
];

function draftFrom(form: FormData): ChoreDraft {
  const when = String(form.get("when") ?? "");
  return {
    title: String(form.get("title") ?? ""),
    assignee_id: String(form.get("who") ?? "") || null,
    cadence: form.get("cadence") as Cadence,
    minutes: Number(form.get("minutes")) || undefined,
    starts_at: when ? `${when}:00` : null,
  };
}

export function NewChoreForm({ members, onAdded, onCancel }: { members: Member[]; onAdded: () => void; onCancel: () => void }) {
  const [problem, setProblem] = useState<string | null>(null);
  const add = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    try {
      await household.addChore(draftFrom(new FormData(event.currentTarget)));
      onAdded();
    } catch (failure) {
      setProblem(failure instanceof ApiProblem ? failure.message : "That didn't save.");
    }
  };
  return (
    <form className="form form-sheet" onSubmit={add} aria-label="New chore">
      <Field label="Chore" name="title" placeholder="Vacuum the lounge" />
      <label className="field">Who<select className="input" name="who"><option value="">Anyone</option>{members.map((member) => <option key={member.id} value={member.id}>{member.name}</option>)}</select></label>
      <Field label="When" name="when" type="datetime-local" />
      <label className="field">Repeats<select className="input" name="cadence">{CADENCES.map((cadence) => <option key={cadence.value} value={cadence.value}>{cadence.label}</option>)}</select></label>
      <Field label="Minutes" name="minutes" type="number" min={1} placeholder="30" />
      {problem && <ProblemNote>{problem}</ProblemNote>}
      <FormActions submitLabel="Add chore" onCancel={onCancel} />
    </form>
  );
}
