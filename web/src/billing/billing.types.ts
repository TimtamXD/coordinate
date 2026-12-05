export interface TodayNotice {
  tone: "butter" | "salmon";
  text: string;
  action?: string;
  canDismiss: boolean;
}

export type CheckoutReturn = "none" | "confirming" | "slow" | "thanks" | "left";
