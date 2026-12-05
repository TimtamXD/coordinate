import { useStillLoading } from "./useStillLoading";

interface LoadingPlaceholderProps {
  label: string;
  tiles?: number;
  panels?: number;
  rows?: number;
}

function placeholders(count: number, className: string) {
  return Array.from({ length: count }, (_, position) => <div key={position} className={`placeholder ${className}`} />);
}

export function LoadingPlaceholder({ label, tiles = 0, panels = 0, rows = 0 }: LoadingPlaceholderProps) {
  const isTakingAWhile = useStillLoading();
  return (
    <div role="status" aria-label={label} className="loading">
      <div className="loading-line"><span className="loading-dot" aria-hidden="true" />{label}…</div>
      {isTakingAWhile && <p className="muted">Still loading. Coordinate wakes up after a quiet spell, this can take a few seconds.</p>}
      {tiles > 0 && <div className="tiles" aria-hidden="true">{placeholders(tiles, "placeholder-tile")}</div>}
      {panels > 0 && <div className="panels" aria-hidden="true">{placeholders(panels, "placeholder-panel")}</div>}
      {rows > 0 && <div className="rows" aria-hidden="true">{placeholders(rows, "placeholder-row")}</div>}
    </div>
  );
}
