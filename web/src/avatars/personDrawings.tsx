import type { PersonAvatar } from "./avatar.types";
import { Dot, DotEyes, Line, Smile } from "./faceParts";

const PETAL_ANGLES = [0, 60, 120, 180, 240, 300];
const STAR_POINTS = Array.from({ length: 16 }, (_, corner) => {
  const radius = corner % 2 === 0 ? 18 : 14.5;
  const angle = (Math.PI * corner) / 8;
  return `${(20 + radius * Math.sin(angle)).toFixed(2)},${(20 - radius * Math.cos(angle)).toFixed(2)}`;
}).join(" ");

export const PERSON_DRAWINGS: Record<PersonAvatar, React.ReactNode> = {
  sunny: (
    <>
      <circle className="avatar-body" cx={20} cy={20} r={18} />
      <DotEyes height={18} />
      <Smile height={24} />
    </>
  ),
  blossom: (
    <>
      {PETAL_ANGLES.map((angle) => (
        <circle key={angle} className="avatar-body" cx={20 + 10 * Math.sin((angle * Math.PI) / 180)} cy={20 - 10 * Math.cos((angle * Math.PI) / 180)} r={8} />
      ))}
      <circle className="avatar-body" cx={20} cy={20} r={12} />
      <Line path="M14 20 Q16 17.5 18 20" />
      <Line path="M22 20 Q24 17.5 26 20" />
      <Smile height={24.5} width={3} depth={3} />
    </>
  ),
  starry: (
    <>
      <polygon className="avatar-body avatar-soft-edge" points={STAR_POINTS} />
      <Dot x={15} y={18} />
      <Line path="M23 18 H27" />
      <Smile height={23.5} />
    </>
  ),
  cloudy: (
    <>
      <path className="avatar-body" d="M10 34 A8.5 8.5 0 0 1 7 17.5 A11.5 11.5 0 0 1 28 11 A11 11 0 0 1 30 34 Z" />
      <Line path="M13.5 22 H17.5" />
      <Line path="M22.5 22 H26.5" />
      <circle className="avatar-ink" cx={20} cy={27.5} r={1.6} />
    </>
  ),
  pebble: (
    <>
      <rect className="avatar-body" x={3} y={4} width={34} height={32} rx={13} />
      <DotEyes height={18} apart={5.5} size={2.4} />
      <ellipse className="avatar-ink-fill" cx={20} cy={26.5} rx={2.2} ry={2.8} />
    </>
  ),
  peachy: (
    <>
      <path className="avatar-body" d="M5 37 V21 A15 15 0 0 1 35 21 V37 Z" />
      <circle className="avatar-cheek" cx={11} cy={26} r={2.6} />
      <circle className="avatar-cheek" cx={29} cy={26} r={2.6} />
      <DotEyes height={22} />
      <Smile height={26.5} width={4} depth={3.5} />
    </>
  ),
};
