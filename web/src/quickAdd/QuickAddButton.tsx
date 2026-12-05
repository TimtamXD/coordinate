import { PlusIcon } from "../ui/Icons";
import { useQuickAdd } from "./QuickAddProvider";

export function QuickAddButton({ className }: { className: string }) {
  const quickAdd = useQuickAdd();
  return (
    <button type="button" className={className} aria-haspopup="dialog" onClick={quickAdd.open}>
      <PlusIcon />
      Add
    </button>
  );
}
