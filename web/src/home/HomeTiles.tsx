import { BagIcon, CheckIcon, LeafIcon, SparkIcon } from "../ui/Icons";
import { Tile } from "../ui/Tile";
import type { LoadedHome } from "./home.types";

function listed(names: string[], nothing: string): string {
  if (names.length === 0) return nothing;
  return names.length <= 2 ? names.join(" and ") : `${names[0]} and ${names.length - 1} more`;
}

export function HomeTiles({ home }: { home: LoadedHome }) {
  const useSoon = home.attention.filter((item) => item.freshness === "use_soon" || item.freshness === "expired");
  const owners = new Set(home.todaysChores.map((chore) => chore.assignee_id));
  return (
    <div className="tiles">
      <Tile tone="sky" icon={<CheckIcon />} label="Today" count={home.todaysChores.length} detail={home.todaysChores.length ? `Shared by ${owners.size}` : "Nothing planned"} />
      <Tile tone="butter" icon={<LeafIcon />} label="Use soon" count={useSoon.length} detail={listed(useSoon.map((item) => item.name), "All fresh")} />
      <Tile tone="salmon" icon={<BagIcon />} label="To buy" count={home.shopping.length} detail={listed(home.shopping.map((entry) => entry.name), "List is empty")} />
      <Tile tone="pink" icon={<SparkIcon />} label="From agents" count={home.notes.length} detail={home.notes.length ? "Latest notes" : "No notes yet"} />
    </div>
  );
}
