import { useEffect, useState } from "react";
import { onProblem } from "../api/problems";
import { forgetKey } from "../session/keyStore";
import { ProblemNote } from "../ui/Note";

export function ProblemBanner() {
  const [message, setMessage] = useState<string | null>(null);
  useEffect(
    () =>
      onProblem((problem) => {
        if (problem.kind === "signed_out") forgetKey();
        setMessage(problem.message);
      }),
    [],
  );
  return message ? <ProblemNote>{message}</ProblemNote> : null;
}
