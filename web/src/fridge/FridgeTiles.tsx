import type { ItemView } from "../api/household.types";
import { BagIcon, LeafIcon } from "../ui/Icons";
import { Tile } from "../ui/Tile";

export function FridgeTiles({ everything, toBuy }: { everything: ItemView[]; toBuy: number }) {
  const useSoon = everything.filter((item) => item.freshness === "use_soon" || item.freshness === "expired");
  const runningLow = everything.filter((item) => item.is_running_low);
  return (
    <div className="tiles">
      <Tile tone="butter" icon={<LeafIcon />} label="Use soon" count={useSoon.length} detail={useSoon.map((item) => item.name).join(", ") || "All fresh"} />
      <Tile tone="pink" icon={<BagIcon />} label="Running low" count={runningLow.length} detail={runningLow.map((item) => item.name).join(", ") || "Well stocked"} />
      <Tile tone="salmon" icon={<BagIcon />} label="To buy" count={toBuy} detail="On the shopping list" />
    </div>
  );
}
