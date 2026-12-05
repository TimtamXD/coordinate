import { useState, type FormEvent } from "react";
import { household } from "../api/household";
import type { ItemDraft, Place } from "../api/household.types";
import { ApiProblem } from "../api/problems";
import { FormActions } from "../ui/FormActions";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { PLACE_NAMES } from "./places";

function draftFrom(form: FormData, place: Place): ItemDraft {
  const lowAt = String(form.get("lowAt") ?? "");
  return {
    name: String(form.get("name") ?? ""),
    place,
    quantity: Number(form.get("quantity") || 0),
    unit: String(form.get("unit") ?? ""),
    use_by: String(form.get("useBy") ?? "") || null,
    low_at: lowAt ? Number(lowAt) : null,
  };
}

export function AddItemForm({ place, onAdded, onCancel }: { place: Place; onAdded: () => void; onCancel: () => void }) {
  const [problem, setProblem] = useState<string | null>(null);
  const add = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    try {
      await household.addItem(draftFrom(new FormData(event.currentTarget), place));
      onAdded();
    } catch (failure) {
      setProblem(failure instanceof ApiProblem ? failure.message : "That didn't save.");
    }
  };
  return (
    <form className="form form-sheet" onSubmit={add} aria-label="Add item">
      <Field label="Item" name="name" placeholder="Milk" />
      <Field label="How much" name="quantity" type="number" min={0} step="any" placeholder="1" />
      <Field label="Unit" name="unit" placeholder="L, kg, bag" />
      <Field label="Use by" name="useBy" type="date" />
      <Field label="Warn me at" name="lowAt" type="number" min={0} step="any" placeholder="optional" />
      {problem && <ProblemNote>{problem}</ProblemNote>}
      <FormActions submitLabel={`Add to ${PLACE_NAMES[place].toLowerCase()}`} onCancel={onCancel} />
    </form>
  );
}
