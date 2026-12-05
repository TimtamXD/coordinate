import { useState, type FormEvent } from "react";
import { pingsApi, remindersApi } from "../api/notifications";
import { useToast } from "../ui/Toast";
import { problemText } from "../ui/problemText";
import { instantFromLocalTime, reachedText } from "./pingWording";
import type { PingTarget, PingTiming } from "./pingSheet.types";

const WHEN_NEEDED = "Pick when it should arrive.";

export function usePingSending(target: PingTarget, onDone: () => void) {
  const { show } = useToast();
  const [message, setMessage] = useState("");
  const [timing, setTiming] = useState<PingTiming>(target.isYou ? "later" : "now");
  const [when, setWhen] = useState("");
  const [problem, setProblem] = useState<string | null>(null);
  const [isSending, setIsSending] = useState(false);
  const sendNow = async () => {
    const sent = await pingsApi.send(target.person.id, message);
    show({ text: reachedText(sent.reached, target.person.name) });
  };
  const setForLater = async () => {
    if (!when) throw new Error(WHEN_NEEDED);
    await remindersApi.set({ for: target.person.id, message, at: instantFromLocalTime(when) });
    show({ text: target.isYou ? "Reminder set." : `Reminder set for ${target.person.name}.` });
  };
  const send = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setIsSending(true);
    setProblem(null);
    try {
      await (timing === "now" ? sendNow() : setForLater());
      onDone();
    } catch (failure) {
      setProblem(failure instanceof Error && failure.message === WHEN_NEEDED ? WHEN_NEEDED : problemText(failure));
    } finally {
      setIsSending(false);
    }
  };
  return { message, setMessage, timing, setTiming, when, setWhen, problem, isSending, send };
}
