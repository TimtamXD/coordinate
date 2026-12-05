import { Button } from "./Button";
import { PlusIcon } from "./Icons";

export function AddButton({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <Button isStrong isPill className="add-button" onClick={onClick}>
      <PlusIcon />
      {label}
    </Button>
  );
}
