import type { AgentAvatar, AgentDrawing } from "./avatar.types";
import { DotEyes, Line, Smile } from "./faceParts";

const PIXEL_SMILE = [[13, 20], [16, 22], [19, 22], [22, 22], [25, 20]];

export const AGENT_DRAWINGS: Record<AgentAvatar, AgentDrawing> = {
  beep: {
    tone: "butter",
    art: (
      <>
        <Line path="M20 5 V10" />
        <circle className="avatar-ink-fill" cx={20} cy={4} r={2.4} />
        <rect className="avatar-ink-fill" x={2.5} y={18} width={4} height={9} rx={1.5} />
        <rect className="avatar-ink-fill" x={33.5} y={18} width={4} height={9} rx={1.5} />
        <rect className="avatar-body" x={6} y={10} width={28} height={25} rx={6} />
        <rect className="avatar-ink-fill" x={13} y={17} width={4} height={4} rx={1} />
        <rect className="avatar-ink-fill" x={23} y={17} width={4} height={4} rx={1} />
        <rect className="avatar-ink" x={14} y={26} width={12} height={4} rx={2} />
        <Line path="M18 26 V30 M22 26 V30" />
      </>
    ),
  },
  visor: {
    tone: "sky",
    art: (
      <>
        <rect className="avatar-body" x={5} y={6} width={30} height={29} rx={13} />
        <rect className="avatar-ink-fill" x={9} y={14} width={22} height={9} rx={4.5} />
        <circle className="avatar-glow" cx={15} cy={18.5} r={1.9} />
        <circle className="avatar-glow" cx={25} cy={18.5} r={1.9} />
        <Smile height={28} width={4} depth={3} />
      </>
    ),
  },
  bolt: {
    tone: "salmon",
    art: (
      <>
        <circle className="avatar-body" cx={20} cy={22} r={16} />
        <path className="avatar-ink-fill" d="M22.5 1 L15.5 10 H20 L17.5 16 L25 7 H20.5 Z" />
        <DotEyes height={21} apart={5.5} size={2} />
        <Line path="M14 28 L17 26 L20 28 L23 26 L26 28" />
      </>
    ),
  },
  orbit: {
    tone: "pink",
    art: (
      <>
        <circle className="avatar-body" cx={20} cy={19} r={14} />
        <ellipse className="avatar-ink" cx={20} cy={24} rx={18.5} ry={4.5} transform="rotate(-14 20 24)" />
        <DotEyes height={15.5} apart={4.5} />
        <Smile height={19.5} width={2.5} depth={2.5} />
      </>
    ),
  },
  sprout: {
    tone: "mint",
    art: (
      <>
        <Line path="M20 13 V7" />
        <path className="avatar-leaf" d="M20 8 Q12.5 9 11.5 2.5 Q18.5 1.5 20 8 Z" />
        <path className="avatar-leaf" d="M20 8 Q26 8.5 27.5 4 Q21.5 2.5 20 8 Z" />
        <rect className="avatar-body" x={6} y={12} width={28} height={23} rx={8} />
        <DotEyes height={21} />
        <Smile height={26} width={4} depth={3.5} />
      </>
    ),
  },
  pixel: {
    tone: "lilac",
    art: (
      <>
        <rect className="avatar-body" x={4} y={5} width={32} height={25} rx={5} />
        <rect className="avatar-ink-fill" x={16} y={30} width={8} height={3} />
        <rect className="avatar-ink-fill" x={11} y={33} width={18} height={3.5} rx={1.5} />
        <rect className="avatar-ink-fill" x={12} y={12} width={3.5} height={3.5} />
        <rect className="avatar-ink-fill" x={24.5} y={12} width={3.5} height={3.5} />
        {PIXEL_SMILE.map(([left, top]) => (
          <rect key={left} className="avatar-ink-fill" x={left} y={top} width={3} height={2.2} />
        ))}
      </>
    ),
  },
};
