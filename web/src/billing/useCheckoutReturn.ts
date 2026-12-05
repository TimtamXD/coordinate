import { useEffect, useState } from "react";
import type { Billing } from "../api/billing.types";
import type { CheckoutReturn } from "./billing.types";

const CHECK_EVERY_MS = 2000;
const SLOW_AFTER_MS = 30_000;
const PAYING_STATES = ["paid", "payment_failed", "cancelling"];

function returnFromAddress(): CheckoutReturn {
  const checkout = new URLSearchParams(window.location.search).get("checkout");
  if (checkout === "done") return "confirming";
  if (checkout === "left") return "left";
  return "none";
}

export function useCheckoutReturn(billing: Billing | null, reload: () => void): { checkoutReturn: CheckoutReturn; checkAgain: () => void } {
  const [checkoutReturn, setCheckoutReturn] = useState(returnFromAddress);
  const isWaiting = checkoutReturn === "confirming" || checkoutReturn === "slow";
  const isPaying = billing?.billing === "on" && PAYING_STATES.includes(billing.state);
  const shownReturn: CheckoutReturn = isWaiting && isPaying ? "thanks" : checkoutReturn;
  useEffect(() => {
    if (shownReturn !== "confirming") return;
    const checking = window.setInterval(reload, CHECK_EVERY_MS);
    const slow = window.setTimeout(() => setCheckoutReturn("slow"), SLOW_AFTER_MS);
    return () => {
      window.clearInterval(checking);
      window.clearTimeout(slow);
    };
  }, [shownReturn, reload]);
  const checkAgain = () => {
    reload();
    setCheckoutReturn("confirming");
  };
  return { checkoutReturn: shownReturn, checkAgain };
}
