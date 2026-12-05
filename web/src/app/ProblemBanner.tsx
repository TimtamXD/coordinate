import { useEffect, useState } from "react";
import { onProblem } from "../api/problems";
import { ProblemNote } from "../ui/Note";

export function ProblemBanner() {
  const [message, setMessage] = useState<string | null>(null);
  useEffect(() => onProblem((problem) => problem.kind === "stopped" && setMessage(problem.message)), []);
  return message ? <ProblemNote>{message}</ProblemNote> : null;
}
