import { useState, type FormEvent } from "react";
import { problemText } from "./problemText";

export function useSubmit(act: (form: FormData) => Promise<void>) {
  const [problem, setProblem] = useState<string | null>(null);
  const [isBusy, setIsBusy] = useState(false);
  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setIsBusy(true);
    try {
      setProblem(null);
      await act(new FormData(event.currentTarget));
    } catch (failure) {
      setProblem(problemText(failure));
    } finally {
      setIsBusy(false);
    }
  };
  return { submit, problem, isBusy };
}
