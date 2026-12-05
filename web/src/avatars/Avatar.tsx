import { toneClass } from "../ui/tones";
import { drawingFor } from "./avatarChoices";
import type { AvatarProps } from "./avatar.types";

export function Avatar({ look, label, size = "row" }: AvatarProps) {
  const drawing = drawingFor(look);
  const naming = label ? { role: "img", "aria-label": label } : { "aria-hidden": true };
  return (
    <svg className={`avatar-art avatar-${size} avatar-${toneClass(drawing.tone)}`} viewBox="0 0 40 40" data-avatar={look.kind} {...naming}>
      {drawing.art}
    </svg>
  );
}
