import { useQuickAdd } from "./QuickAddProvider";
import { QuickAddSheet } from "./QuickAddSheet";

export function QuickAddSheetWhenOpen({ currentPath }: { currentPath: string }) {
  return useQuickAdd().isOpen ? <QuickAddSheet currentPath={currentPath} /> : null;
}
