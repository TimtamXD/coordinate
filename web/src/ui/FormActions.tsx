import { Button } from "./Button";

export function FormActions({ submitLabel, onCancel }: { submitLabel: string; onCancel: () => void }) {
  return (
    <div className="form-actions">
      <Button type="submit" isStrong>{submitLabel}</Button>
      <Button onClick={onCancel}>Cancel</Button>
    </div>
  );
}
