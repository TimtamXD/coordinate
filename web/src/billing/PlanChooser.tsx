import { useState } from "react";
import { billingApi } from "../api/billing";
import type { BillingOn, PlanName } from "../api/billing.types";
import { Button } from "../ui/Button";
import { ProblemNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { useSubmit } from "../ui/useSubmit";
import { firstPaymentLine, money, priceFor, yearlySavingLine } from "./billingWording";

const PLAN_OPTIONS: { plan: PlanName; name: string; badge?: string }[] = [
  { plan: "yearly", name: "Yearly", badge: "Best value" },
  { plan: "monthly", name: "Monthly" },
];

function detailFor(view: BillingOn, plan: PlanName): string {
  return plan === "yearly" ? yearlySavingLine(view.prices) : `${money(priceFor(view.prices, "monthly").cents * 12)} over a year`;
}

export function PlanChooser({ view }: { view: BillingOn }) {
  const [plan, setPlan] = useState<PlanName>("yearly");
  const { submit, isBusy, problem } = useSubmit(async () => {
    const page = await billingApi.startCheckout(plan);
    window.location.assign(page.url);
  });
  return (
    <Panel title="Choose a plan" tone="blue">
      <form aria-label="Choose a plan" onSubmit={submit}>
      <fieldset className="plan-options">
        <legend className="visually-hidden">Plan</legend>
        {PLAN_OPTIONS.map((option) => {
          const price = priceFor(view.prices, option.plan);
          return (
            <label key={option.plan} className="plan-option">
              <input type="radio" name="plan" value={option.plan} checked={plan === option.plan} onChange={() => setPlan(option.plan)} />
              <span className="plan-option-words">
                <strong>{option.name} {option.badge && <span className="chip tone-sky">{option.badge}</span>}</strong>
                <span className="muted">{detailFor(view, option.plan)}</span>
                {plan === option.plan && <span className="plan-option-selected">✓ Selected</span>}
              </span>
              <span className="plan-option-price"><span className="mono">{money(price.cents)}</span><span className="muted">a {price.every}</span></span>
            </label>
          );
        })}
      </fieldset>
      <p className="muted">One price for the whole household.</p>
      <Button isStrong type="submit" disabled={isBusy}>Continue to payment</Button>
      <p className="muted">Opens Stripe’s secure page. Pay with Apple Pay or a card. Coordinate never sees your card.</p>
      <p className="muted">{firstPaymentLine(view, plan)}</p>
      {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
    </Panel>
  );
}
