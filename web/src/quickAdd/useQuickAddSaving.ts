import { useState, type FormEvent } from "react";
import { household, undoLatestChangeTo } from "../api/household";
import type { Place } from "../api/household.types";
import { ApiProblem } from "../api/problems";
import type { JustAdded, TypedKind } from "./quickAdd.types";
import { choreDraftFor, hasWords, itemDraftFor, QUICK_ADD_WORDS, shoppingDraftFor } from "./quickAddKinds";
import { useQuickAdd } from "./QuickAddProvider";

const COULD_NOT_SAVE = "That didn’t save, your words are still here. Check your connection and tap Add again.";

async function saveTyped(kind: TypedKind, typed: string, assigneeId: string | null, place: Place): Promise<string> {
  if (kind === "chore") return (await household.addChore(choreDraftFor(typed, assigneeId))).id;
  if (kind === "item") return (await household.addItem(itemDraftFor(typed, place))).id;
  return (await household.addToShopping(shoppingDraftFor(typed))).id;
}

export function useQuickAddSaving(kind: TypedKind) {
  const quickAdd = useQuickAdd();
  const [assigneeId, setAssigneeId] = useState<string | null>(null);
  const [place, setPlace] = useState<Place>("fridge");
  const [problem, setProblem] = useState<string | null>(null);
  const [justAdded, setJustAdded] = useState<JustAdded | null>(null);
  const [isSaving, setIsSaving] = useState(false);
  const add = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!hasWords(quickAdd.typed)) return setProblem(QUICK_ADD_WORDS[kind].nothingTyped);
    setIsSaving(true);
    try {
      const recordId = await saveTyped(kind, quickAdd.typed, assigneeId, place);
      setJustAdded({ text: QUICK_ADD_WORDS[kind].added(quickAdd.typed.trim()), recordId });
      setProblem(null);
      quickAdd.setTyped("");
      quickAdd.noteChange();
    } catch (failure) {
      setProblem(failure instanceof ApiProblem && failure.kind === "refused" ? failure.message : COULD_NOT_SAVE);
    } finally {
      setIsSaving(false);
    }
  };
  const undo = async () => {
    if (!justAdded) return;
    await undoLatestChangeTo(justAdded.recordId);
    setJustAdded(null);
    quickAdd.noteChange();
  };
  return { assigneeId, setAssigneeId, place, setPlace, problem, justAdded, isSaving, add, undo };
}
