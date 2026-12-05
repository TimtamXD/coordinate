export function Dot({ x, y, size = 1.9 }: { x: number; y: number; size?: number }) {
  return <circle className="avatar-ink-fill" cx={x} cy={y} r={size} />;
}

export function Line({ path }: { path: string }) {
  return <path className="avatar-ink" d={path} />;
}

export function DotEyes({ height, apart = 5, size }: { height: number; apart?: number; size?: number }) {
  return (
    <>
      <Dot x={20 - apart} y={height} size={size} />
      <Dot x={20 + apart} y={height} size={size} />
    </>
  );
}

export function Smile({ height, width = 5.5, depth = 5 }: { height: number; width?: number; depth?: number }) {
  return <Line path={`M${20 - width} ${height} Q20 ${height + depth} ${20 + width} ${height}`} />;
}
