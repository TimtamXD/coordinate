import { useState } from "react";

export function useConfirm<Question>() {
  const [question, setQuestion] = useState<Question | null>(null);
  return { question, ask: setQuestion, cancel: () => setQuestion(null) };
}
