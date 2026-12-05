import type { ChildrenProps } from "./ui.types";

function Icon({ children }: ChildrenProps) {
  return (
    <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
      {children}
    </svg>
  );
}

export const CheckIcon = () => <Icon><path d="M5 12l4 4 10-10" /></Icon>;
export const LeafIcon = () => <Icon><path d="M5 19c0-9 6-14 14-14 0 8-5 14-14 14z" /><path d="M5 19l7-7" /></Icon>;
export const BagIcon = () => <Icon><path d="M5 8h14l-1 12H6z" /><path d="M9 8a3 3 0 016 0" /></Icon>;
export const SparkIcon = () => <Icon><path d="M12 3v6M12 15v6M3 12h6M15 12h6" /></Icon>;
export const BellIcon = () => <Icon><path d="M6 16V11a6 6 0 0112 0v5l2 2H4z" /><path d="M10 20a2 2 0 004 0" /></Icon>;
export const HouseIcon = () => <Icon><path d="M3 11l9-7 9 7v9H3z" /></Icon>;

export function HouseDoodle() {
  return (
    <svg role="img" aria-label="Line drawing of a house and a fridge" width="150" height="96" viewBox="0 0 150 96" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
      <path d="M10 90h130" />
      <path d="M24 90V46l40-30 40 30v44" />
      <rect x="54" y="60" width="20" height="30" />
      <rect x="112" y="40" width="26" height="50" rx="3" />
      <path d="M112 58h26M117 46v6M117 64v8" />
      <circle cx="94" cy="20" r="7" />
    </svg>
  );
}
export const ChoresIcon = () => <Icon><circle cx="12" cy="12" r="9" /><path d="M8 12l3 3 5-6" /></Icon>;
export const FridgeIcon = () => <Icon><rect x="6" y="3" width="12" height="18" rx="2" /><path d="M6 10h12M9 6v2M9 13v3" /></Icon>;
export const PeopleIcon = () => <Icon><circle cx="9" cy="8" r="3" /><circle cx="17" cy="9" r="2.5" /><path d="M3 20c0-3 3-5 6-5s6 2 6 5M15 15c3 0 6 1.5 6 4.5" /></Icon>;
export const BackIcon = () => <Icon><path d="M15 5l-7 7 7 7" /></Icon>;
export const CloseIcon = () => <Icon><path d="M6 6l12 12M18 6L6 18" /></Icon>;
export const PlusIcon = () => <Icon><path d="M12 5v14M5 12h14" /></Icon>;
