import type { BillingOn } from "../api/billing.types";
import { Button } from "../ui/Button";
import { EmptyNote, StatusNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import type { CheckoutReturn } from "./billing.types";
import { PlanChooser } from "./PlanChooser";
import { PlanStatus } from "./PlanStatus";
import { billingIsOn, useBilling } from "./useBilling";
import { useCheckoutReturn } from "./useCheckoutReturn";

const RETURN_NOTES: Partial<Record<CheckoutReturn, string>> = {
  confirming: "Confirming your payment… This usually takes a few seconds.",
  slow: "Stripe hasn’t confirmed yet. If you paid, it will show here soon.",
  left: "No payment was taken. Your trial carries on.",
};

function ReturnNote({ checkoutReturn, view, onCheckAgain }: { checkoutReturn: CheckoutReturn; view: BillingOn; onCheckAgain: () => void }) {
  if (checkoutReturn === "thanks") return <StatusNote>Thanks! You’re on {view.plan === "yearly" ? "Yearly" : "Monthly"}.</StatusNote>;
  const note = RETURN_NOTES[checkoutReturn];
  if (!note) return null;
  return (
    <StatusNote>
      {note} {checkoutReturn === "slow" && <Button isPill onClick={onCheckAgain}>Check again</Button>}
    </StatusNote>
  );
}

function ownerSentence(owners: string[]): string {
  const names = owners.join(" or ") || "An owner";
  return `${names} ${owners.length > 1 ? "are owners" : "is the owner"}, so only ${names} can choose or change the plan.`;
}

export function BillingPage() {
  const billing = useBilling();
  const { checkoutReturn, checkAgain } = useCheckoutReturn(billing.value, billing.reload);
  const view = billingIsOn(billing.value) ? billing.value : null;
  const isPaying = view !== null && ["paid", "payment_failed", "cancelling"].includes(view.state);
  return (
    <>
      <PageHeader kicker="Your household" title="Plan & billing" />
      {billing.isLoading && !view && <StatusNote>Loading your plan…</StatusNote>}
      {!billing.isLoading && !view && <EmptyNote>This copy of Coordinate is free. There’s no plan to pay for.</EmptyNote>}
      {view && (
        <div className="billing-page">
          <ReturnNote checkoutReturn={checkoutReturn} view={view} onCheckAgain={checkAgain} />
          <PlanStatus view={view} />
          {view.can_manage && !isPaying && <PlanChooser view={view} />}
          {!view.can_manage && <p className="muted">{ownerSentence(view.owners)}</p>}
          <p className="muted">Prices are in Australian dollars and are the full price you pay. Your plan renews each year (or month) until you cancel. Cancel any time online in Plan & billing, Manage billing. You keep everything until the end of what you paid for.</p>
        </div>
      )}
    </>
  );
}
