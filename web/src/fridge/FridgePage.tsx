import { useState } from "react";
import { localToday } from "../time/formatting";
import { Button } from "../ui/Button";
import { HouseDoodle } from "../ui/Icons";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { EmptyNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import { AddButton } from "../ui/AddButton";
import { AddItemForm } from "./AddItemForm";
import { FridgeTiles } from "./FridgeTiles";
import { ItemRows } from "./ItemRows";
import { ItemsTable } from "./ItemsTable";
import { PLACE_NAMES, PLACES } from "./places";
import { ShoppingList } from "./ShoppingList";
import { useFridge } from "./useFridge";

export function FridgePage() {
  const today = localToday();
  const [isAdding, setIsAdding] = useState(false);
  const shown = useFridge();
  const { fridge, everything, members, place } = shown;
  const here = everything.filter((item) => item.place === place);
  const showsItems = !shown.isShoppingList;
  return (
    <>
      <PageHeader kicker="What we have" title="Fridge & house" art={<HouseDoodle />} />
      {fridge.value && <FridgeTiles everything={everything} toBuy={shown.shopping.length} />}
      <div className="toolbar">
        <div role="tablist" aria-label="Where it lives" className="toolbar place-tabs">
          {PLACES.map((option) => (
            <Button key={option} role="tab" isPill isStrong={option === shown.placeShown} aria-selected={option === shown.placeShown} onClick={() => shown.showPlace(option)}>
              {PLACE_NAMES[option]} · {everything.filter((item) => item.place === option).length}
            </Button>
          ))}
          <Button role="tab" isPill isStrong={shown.isShoppingList} aria-selected={shown.isShoppingList} onClick={shown.showShoppingList}>
            Shopping list · {shown.shopping.length}
          </Button>
        </div>
        <span className="spacer" />
        {showsItems && <AddButton label="Add item" onClick={() => setIsAdding(!isAdding)} />}
      </div>
      {showsItems && isAdding && <AddItemForm place={place} onAdded={() => { setIsAdding(false); fridge.reload(); }} onCancel={() => setIsAdding(false)} />}
      {fridge.isLoading && <LoadingPlaceholder label="Loading the fridge" rows={5} />}
      {shown.isShoppingList && fridge.value && <ShoppingList entries={shown.shopping} members={members} onBought={shown.bought} />}
      {showsItems && fridge.value && here.length === 0 && (
        <EmptyNote>Nothing in the {PLACE_NAMES[place].toLowerCase()} yet. Add items, or tell your agent: “We just bought eggs, milk and spinach.”</EmptyNote>
      )}
      {showsItems && here.length > 0 && <ItemsTable items={here} members={members} today={today} onChangeAmount={shown.changeAmount} />}
      {showsItems && here.length > 0 && <ItemRows placeName={PLACE_NAMES[place]} items={here} members={members} today={today} onChangeAmount={shown.changeAmount} />}
    </>
  );
}
