import { useState } from "react";
import { backups } from "../api/backup";
import { ApiProblem } from "../api/problems";
import { problemText } from "../ui/problemText";
import { isTooBigToRestore, totalOf } from "./backupWording";
import type { RestoreState } from "./restoring.types";

const TOO_BIG = { stage: "problem", title: "This file is over 25 MB, too big to restore", detail: "Nothing was changed. A household backup is usually well under 1 MB." } as const;

const OFFLINE = { stage: "problem", title: "Couldn't reach Coordinate", detail: "Nothing was changed. Try again in a moment." } as const;

function problemFrom(failure: unknown): RestoreState {
  if (failure instanceof ApiProblem && failure.kind === "stopped") return OFFLINE;
  const [title, ...rest] = problemText(failure).split(". ");
  return { stage: "problem", title, detail: rest.join(". ") };
}

export function useRestore(onRestored: () => void) {
  const [state, setState] = useState<RestoreState>({ stage: "idle" });
  const check = async (file: File) => {
    if (isTooBigToRestore(file.size)) return setState(TOO_BIG);
    setState({ stage: "checking", fileName: file.name });
    try {
      const fileText = await file.text();
      const summary = await backups.preview(fileText);
      setState(totalOf(summary.adds) === 0 ? { stage: "nothing-new", summary } : { stage: "preview", summary, fileText });
    } catch (failure) {
      setState(problemFrom(failure));
    }
  };
  const confirm = async (fileText: string) => {
    try {
      const summary = await backups.restore(fileText);
      setState({ stage: "restored", summary });
      onRestored();
    } catch (failure) {
      setState(problemFrom(failure));
    }
  };
  const cancel = () => setState({ stage: "idle" });
  return { state, check, confirm, cancel };
}
