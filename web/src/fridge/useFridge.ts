import { useState } from "react";
import { household, undoLatestChangeTo } from "../api/household";
import type { ItemView, Place, ShoppingEntry } from "../api/household.types";
import { useResource } from "../api/useResource";
import { useHouseholdChanges } from "../quickAdd/QuickAddProvider";
import { useToast } from "../ui/Toast";
import { amountLabel } from "./fridgeLabels";

async function loadFridge() {
  const [everything, members, shopping] = await Promise.all([household.items(), household.members(), household.shopping()]);
  return { everything, members, shopping };
}

export function useFridge() {
  const [place, setPlace] = useState<Place>("fridge");
  const [isShoppingList, setIsShoppingList] = useState(false);
  const fridge = useResource(loadFridge, useHouseholdChanges());
  const toast = useToast();
  const showWithUndo = (text: string, recordId: string) => toast.show({ text, undo: async () => { await undoLatestChangeTo(recordId); fridge.reload(); } });
  const changeAmount = async (item: ItemView, change: number) => {
    const changed = await household.changeAmount(item.id, change);
    fridge.reload();
    showWithUndo(`${item.name}: ${amountLabel(changed)}`, item.id);
  };
  const bought = async (entry: ShoppingEntry) => {
    await household.markBought(entry.id);
    fridge.reload();
    showWithUndo(`Bought ${entry.name}`, entry.id);
  };
  const showPlace = (option: Place) => {
    setPlace(option);
    setIsShoppingList(false);
  };
  return {
    fridge,
    everything: fridge.value?.everything ?? [],
    members: fridge.value?.members ?? [],
    shopping: fridge.value?.shopping ?? [],
    placeShown: isShoppingList ? null : place,
    place,
    isShoppingList,
    showPlace,
    showShoppingList: () => setIsShoppingList(true),
    changeAmount,
    bought,
  };
}
