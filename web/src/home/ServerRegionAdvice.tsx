import { hosting } from "../api/hosting";
import { useResource } from "../api/useResource";
import { useHousehold } from "../app/householdContext";
import { Panel } from "../ui/Panel";

const VERCEL_DASHBOARD = "https://vercel.com/dashboard";

function OwnersRegionAdvice() {
  const advice = useResource(hosting.regionAdvice).value;
  if (!advice) return null;
  return (
    <Panel title="Make Coordinate faster" tone="pink">
      <p>Coordinate runs in {advice.runs_in}, but your database is in {advice.database_in}. Every change travels between them, so pages are slow.</p>
      <ol className="steps">
        <li>Open your project in Vercel</li>
        <li>Settings › Functions › Function Region</li>
        <li>Choose {advice.move_to} ({advice.move_to_code}) and save</li>
        <li>Deployments › Redeploy</li>
      </ol>
      <a className="button button-strong" href={VERCEL_DASHBOARD} target="_blank" rel="noreferrer">Open Vercel</a>
      <p className="muted">Only owners see this. It goes away once they're together.</p>
    </Panel>
  );
}

export function ServerRegionAdvice() {
  const { current } = useHousehold();
  return current.role === "owner" ? <OwnersRegionAdvice /> : null;
}
