import type { MainPlace } from "./places.types";

export const MAIN_PLACES: MainPlace[] = [
  { path: "/", label: "Home" },
  { path: "/chores", label: "Chores" },
  { path: "/fridge", label: "Fridge & house" },
  { path: "/people", label: "People & agents" },
];

export const FEEDBACK_PLACE: MainPlace = { path: "/feedback", label: "Send feedback" };

export function placeForPath(path: string): MainPlace {
  return [...MAIN_PLACES, FEEDBACK_PLACE].find((place) => place.path === path) ?? MAIN_PLACES[0];
}
