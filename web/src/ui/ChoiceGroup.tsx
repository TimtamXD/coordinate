import { Button } from "./Button";
import type { ChoiceGroupProps } from "./ui.types";

export function ChoiceGroup({ label, choices, chosen, onChoose }: ChoiceGroupProps) {
  return (
    <div className="choice-group">
      <span className="field-legend">{label}</span>
      <div role="group" aria-label={label} className="choice-chips">
        {choices.map((choice) => (
          <Button key={choice.value} isPill isStrong={choice.value === chosen} aria-pressed={choice.value === chosen} onClick={() => onChoose(choice.value)}>
            {choice.label}
          </Button>
        ))}
      </div>
    </div>
  );
}
