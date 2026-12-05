import { useState } from "react";
import { billingApi } from "../api/billing";
import type { BillingOn } from "../api/billing.types";
import { Button } from "../ui/Button";
import { ProblemNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";
import { problemText } from "../ui/problemText";
import { planDetail, planTitle } from "./billingWording";

const TONE_FOR_STATE = { trial: "cream", paid: "blue", payment_failed: "pink", cancelling: "cream", ended: "pink" } as const;
const MANAGE_LABEL = { trial: "", paid: "Manage billing", payment_failed: "Update your card", cancelling: "Undo cancel", ended: "" } as const;

function ManageButton({ label }: { label: string }) {
  const [problem, setProblem] = useState<string | null>(null);
  const openStripe = async () => {
    try {
      setProblem(null);
      window.location.assign((await billingApi.manage()).url);
    } catch (failure) {
      setProblem(problemText(failure));
    }
  };
  return (
    <>
      <div><Button isPill onClick={openStripe}>{label}</Button></div>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </>
  );
}

export function PlanStatus({ view }: { view: BillingOn }) {
  const manageLabel = view.can_manage ? MANAGE_LABEL[view.state] : "";
  return (
    <Panel title="Your plan" tone={TONE_FOR_STATE[view.state]}>
      <Row>
        <strong>{planTitle(view)}</strong>
        <span className="muted"> · {planDetail(view)}</span>
      </Row>
      {view.state === "payment_failed" && <p className="muted">Stripe tries again over the next week and everything keeps working meanwhile. If the last try fails too, Coordinate becomes look-only until the card is updated.</p>}
      {view.state === "ended" && <p className="muted">Everything is kept for 12 months after a plan ends. You can still look, download a backup, leave or delete.</p>}
      {manageLabel && <ManageButton label={manageLabel} />}
      {view.state === "paid" && view.can_manage && <p className="muted">Manage billing opens Stripe, where you can switch between monthly and yearly, update your card, see receipts or cancel.</p>}
    </Panel>
  );
}
