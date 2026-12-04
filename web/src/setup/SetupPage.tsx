import { useState, type FormEvent } from "react";
import { household } from "../api/household";
import { ApiProblem } from "../api/problems";
import { forgetKey, saveKey } from "../session/keyStore";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { HouseDoodle } from "../ui/Icons";
import { ProblemNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";

interface SetupPageProps {
  isHomeSetUp: boolean;
  onReady: () => void;
}

function problemText(problem: unknown): string {
  return problem instanceof ApiProblem ? problem.message : "That didn't work. Try again.";
}

function NewHomeForm({ onReady }: { onReady: () => void }) {
  const [problem, setProblem] = useState<string | null>(null);
  const start = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    try {
      const invitation = await household.setUp(String(form.get("home")), String(form.get("name")));
      saveKey(invitation.key);
      onReady();
    } catch (failure) {
      setProblem(problemText(failure));
    }
  };
  return (
    <form className="form" onSubmit={start}>
      <Field label="Name your home" name="home" placeholder="Our place" />
      <Field label="Your name" name="name" placeholder="Alex" />
      <Button type="submit" isStrong>Start</Button>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}

function KeyForm({ onReady }: { onReady: () => void }) {
  const [problem, setProblem] = useState<string | null>(null);
  const useKey = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    saveKey(String(new FormData(event.currentTarget).get("key")).trim());
    try {
      await household.me();
      onReady();
    } catch {
      forgetKey();
      setProblem("That key doesn't work. Ask someone in your home for a fresh one.");
    }
  };
  return (
    <form className="form" onSubmit={useKey}>
      <Field label="Your key" name="key" autoComplete="off" />
      <Button type="submit" isStrong>Use this key</Button>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}

export function SetupPage({ isHomeSetUp, onReady }: SetupPageProps) {
  return (
    <main className="setup">
      <PageHeader kicker="Coordinate" title={isHomeSetUp ? "Welcome back" : "Set up your home"} art={<HouseDoodle />} />
      <p className="muted">
        {isHomeSetUp
          ? "This home is already set up. Paste the key someone in your home gave you."
          : "Everything stays on this computer. You can add the people you live with next."}
      </p>
      {isHomeSetUp ? <KeyForm onReady={onReady} /> : <NewHomeForm onReady={onReady} />}
    </main>
  );
}
