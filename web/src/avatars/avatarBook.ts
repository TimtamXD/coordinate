import { createContext, useContext } from "react";
import type { AvatarBookValue } from "./avatar.types";

const EMPTY_BOOK: AvatarBookValue = { people: [], agents: [], reload: () => undefined };

export const AvatarBookContext = createContext<AvatarBookValue>(EMPTY_BOOK);

export function useAvatarBook(): AvatarBookValue {
  return useContext(AvatarBookContext);
}
