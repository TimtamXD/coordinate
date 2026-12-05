import { useRef, useState, type FormEvent } from "react";
import { feedbackApi } from "../api/feedback";
import { ApiProblem } from "../api/problems";
import type { FeedbackKind } from "./feedback.types";

const BLANK_PROBLEM = "Write a few words first.";
const NOT_SAVED_PROBLEM = "That didn’t save, so your words are still here. Make sure Coordinate is still open on the home computer, then press Send feedback again.";
const SAVED_STATUS = "Thanks, your feedback is saved.";

function problemFor(failure: unknown): string {
  return failure instanceof ApiProblem && failure.kind === "refused" ? failure.message : NOT_SAVED_PROBLEM;
}

export function useFeedbackSending(onSent: () => void) {
  const [kind, setKind] = useState<FeedbackKind>("idea");
  const [message, setMessage] = useState("");
  const [status, setStatus] = useState("");
  const [problem, setProblem] = useState<string | null>(null);
  const [isSending, setIsSending] = useState(false);
  const messageBox = useRef<HTMLTextAreaElement>(null);
  const finish = (nextProblem: string | null) => {
    setProblem(nextProblem);
    setIsSending(false);
    messageBox.current?.focus();
  };
  const send = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (isSending) return;
    if (!message.trim()) return finish(BLANK_PROBLEM);
    setIsSending(true);
    setStatus("Sending…");
    try {
      await feedbackApi.send({ kind, message });
      setMessage("");
      setStatus(SAVED_STATUS);
      finish(null);
      onSent();
    } catch (failure) {
      setStatus("");
      finish(problemFor(failure));
    }
  };
  return { kind, setKind, message, setMessage, status, problem, isSending, messageBox, send };
}
