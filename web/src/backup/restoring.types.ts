import type { RestoreSummary } from "../api/backup.types";

export type RestoreState =
  | { stage: "idle" }
  | { stage: "checking"; fileName: string }
  | { stage: "preview"; summary: RestoreSummary; fileText: string }
  | { stage: "nothing-new"; summary: RestoreSummary }
  | { stage: "restored"; summary: RestoreSummary }
  | { stage: "problem"; title: string; detail: string };
