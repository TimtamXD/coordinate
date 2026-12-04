import { toneClass } from "./tones";

export function Chip({ text, tone }: { text: string; tone: string }) {
  return <span className={`chip ${toneClass(tone)}`}>{text}</span>;
}
