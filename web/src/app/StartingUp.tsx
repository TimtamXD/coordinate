export function StartingUp() {
  return (
    <div role="status" className="starting-up">
      <div className="starting-up-name">Coordinate</div>
      <div className="starting-up-dots" aria-hidden="true"><span /><span /><span /></div>
      <div className="muted">Opening your home…</div>
    </div>
  );
}
