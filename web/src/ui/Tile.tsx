import type { ReactNode } from "react";
import { toneClass } from "./tones";
import type { Tone } from "./ui.types";

interface TileProps {
  tone: Tone;
  icon: ReactNode;
  label: string;
  count: number;
  detail: string;
}

export function Tile({ tone, icon, label, count, detail }: TileProps) {
  return (
    <div className={`tile ${toneClass(tone)}`}>
      <div className="tile-top">
        {icon}
        <span>{label}</span>
      </div>
      <div className="tile-number"><span key={count} className="rolling-number">{count}</span></div>
      <div className="tile-sub">{detail}</div>
    </div>
  );
}
