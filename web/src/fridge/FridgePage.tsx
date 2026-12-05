import { useState } from "react";
import { household, undoLatestChangeTo } from "../api/household";
import type { ItemView, Place } from "../api/household.types";
import { useResource } from "../api/useResource";
import { localToday } from "../time/formatting";
import { Button } from "../ui/Button";
import { HouseDoodle } from "../ui/Icons";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { EmptyNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import { useToast } from "../ui/Toast";
import { AddButton } from "../ui/AddButton";
import { AddItemForm } from "./AddItemForm";
import { amountLabel } from "./fridgeLabels";
import { FridgeTiles } from "./FridgeTiles";
import { ItemRows } from "./ItemRows";
import { ItemsTable } from "./ItemsTable";
import { PLACE_NAMES, PLACES } from "./places";

async function loadFridge() {
  const [everything, members, shopping] = await Promise.all([household.items(), household.members(), household.shopping()]);
  return { everything, members, shopping };
}

export function FridgePage() {
  const today = localToday();
  const [place, setPlace] = useState<Place>("fridge");
  const [isAdding, setIsAdding] = useState(false);
  const fridge = useResource(loadFridge);
  const toast = useToast();
  const everything = fridge.value?.everything ?? [];
  const here = everything.filter((item) => item.place === place);
  const changeAmount = async (item: ItemView, change: number) => {
    const changed = await household.changeAmount(item.id, change);
    fridge.reload();
    toast.show({ text: `${item.name}: ${amountLabel(changed)}`, undo: async () => { await undoLatestChangeTo(item.id); fridge.reload(); } });
  };
  return (
    <>
      <PageHeader kicker="What we have" title="Fridge & house" art={<HouseDoodle />} />
      {fridge.value && <FridgeTiles everything={everything} toBuy={fridge.value.shopping.length} />}
      <div className="toolbar">
        <div role="tablist" aria-label="Where it lives" className="toolbar place-tabs">
          {PLACES.map((option) => (
            <Button key={option} role="tab" isPill isStrong={option === place} aria-selected={option === place} onClick={() => setPlace(option)}>
              {PLACE_NAMES[option]} · {everything.filter((item) => item.place === option).length}
            </Button>
          ))}
        </div>
        <span className="spacer" />
        <AddButton label="Add item" onClick={() => setIsAdding(!isAdding)} />
      </div>
      {isAdding && <AddItemForm place={place} onAdded={() => { setIsAdding(false); fridge.reload(); }} onCancel={() => setIsAdding(false)} />}
      {fridge.isLoading && <LoadingPlaceholder label="Loading the fridge" rows={5} />}
      {fridge.value && here.length === 0 && (
        <EmptyNote>Nothing in the {PLACE_NAMES[place].toLowerCase()} yet. Add items, or tell your agent: “We just bought eggs, milk and spinach.”</EmptyNote>
      )}
      {here.length > 0 && <ItemsTable items={here} members={fridge.value?.members ?? []} today={today} onChangeAmount={changeAmount} />}
      {here.length > 0 && <ItemRows placeName={PLACE_NAMES[place]} items={here} members={fridge.value?.members ?? []} today={today} onChangeAmount={changeAmount} />}
    </>
  );
}
