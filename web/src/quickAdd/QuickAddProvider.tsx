import { createContext, useContext, useMemo, useState } from "react";
import type { ChildrenProps } from "../ui/ui.types";
import type { QuickAddControls, QuickAddKind } from "./quickAdd.types";

const QuickAddContext = createContext<QuickAddControls | null>(null);

export function useQuickAdd(): QuickAddControls {
  const controls = useContext(QuickAddContext);
  if (!controls) throw new Error("useQuickAdd needs the QuickAddProvider around it");
  return controls;
}

export function useHouseholdChanges(): string {
  return String(useContext(QuickAddContext)?.changes ?? 0);
}

export function QuickAddProvider({ children }: ChildrenProps) {
  const [isOpen, setIsOpen] = useState(false);
  const [kind, setKind] = useState<QuickAddKind | null>(null);
  const [typed, setTyped] = useState("");
  const [changes, setChanges] = useState(0);
  const controls = useMemo<QuickAddControls>(() => ({
    isOpen,
    open: () => setIsOpen(true),
    close: () => {
      setIsOpen(false);
      setKind(null);
    },
    kind,
    chooseKind: setKind,
    typed,
    setTyped,
    changes,
    noteChange: () => setChanges((current) => current + 1),
  }), [isOpen, kind, typed, changes]);
  return <QuickAddContext.Provider value={controls}>{children}</QuickAddContext.Provider>;
}
