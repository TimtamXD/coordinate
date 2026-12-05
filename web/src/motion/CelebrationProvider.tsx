import { createContext, useCallback, useContext, useMemo, useRef, useState } from "react";
import type { Member } from "../api/household.types";
import { centreOf, launchPiece } from "./confettiArt";
import { confettiPieces } from "./confettiPieces";
import { isPhoneWidth, prefersCalm } from "./prefersCalm";
import { PartyBanner } from "./PartyBanner";
import { createSoundPlayer, openBrowserAudio } from "./soundPlayer";
import type { CelebrationProviderProps, Celebrations } from "./celebration.types";

const PARTY_MILLISECONDS = 3000;
const STICKER_MILLISECONDS = 1200;
const NEWS_MILLISECONDS = 3500;
const MOST_FLYING_PIECES = 24;
const ALL_DONE = "All done today";

const CelebrationContext = createContext<Celebrations | null>(null);

export function useCelebrations(): Celebrations {
  const celebrations = useContext(CelebrationContext);
  if (!celebrations) throw new Error("useCelebrations needs a CelebrationProvider");
  return celebrations;
}

function browserStore(): Storage {
  return window.localStorage;
}

export function CelebrationProvider({ children, store = browserStore(), openAudio = openBrowserAudio }: CelebrationProviderProps) {
  const layer = useRef<HTMLDivElement>(null);
  const partyTimer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const [partyPeople, setPartyPeople] = useState<Member[] | null>(null);
  const [isStickerShown, setIsStickerShown] = useState(false);
  const [announcement, setAnnouncement] = useState("");
  const [news, setNews] = useState<string | null>(null);
  const sounds = useMemo(() => createSoundPlayer(store, openAudio), [store, openAudio]);

  const showSticker = useCallback(() => {
    setIsStickerShown(true);
    setTimeout(() => setIsStickerShown(false), STICKER_MILLISECONDS);
  }, []);

  const celebrateTick = useCallback((from: Element | null) => {
    sounds.play("pop");
    if (prefersCalm()) return showSticker();
    const flying = layer.current;
    if (!flying || flying.querySelectorAll(".confetti-piece").length >= MOST_FLYING_PIECES) return;
    confettiPieces("burst").forEach((piece) => launchPiece(flying, piece, centreOf(from)));
  }, [sounds, showSticker]);

  const cancelParty = useCallback(() => {
    clearTimeout(partyTimer.current);
    setPartyPeople(null);
    setAnnouncement("");
    layer.current?.getAnimations?.({ subtree: true }).forEach((flight) => flight.cancel());
  }, []);

  const throwParty = useCallback((people: Member[]) => {
    sounds.play("party");
    setAnnouncement(ALL_DONE);
    setPartyPeople(people);
    clearTimeout(partyTimer.current);
    partyTimer.current = setTimeout(() => setPartyPeople(null), PARTY_MILLISECONDS);
    const flying = layer.current;
    if (prefersCalm() || !flying) return;
    confettiPieces("party", Math.random, { isPhone: isPhoneWidth() }).forEach((piece) => launchPiece(flying, piece, null));
  }, [sounds]);

  const shareNews = useCallback((text: string) => {
    setNews(text);
    setAnnouncement(text);
    setTimeout(() => setNews(null), NEWS_MILLISECONDS);
  }, []);

  const celebrations = useMemo(() => ({ celebrateTick, throwParty, cancelParty, shareNews, sounds }), [celebrateTick, throwParty, cancelParty, shareNews, sounds]);
  return (
    <CelebrationContext.Provider value={celebrations}>
      {children}
      <div ref={layer} className="confetti-layer" aria-hidden="true">
        {isStickerShown && <span className="nice-sticker">Nice!</span>}
        {partyPeople && <PartyBanner people={partyPeople} />}
        {news && <span className="news-sticker">{news}</span>}
      </div>
      <div aria-live="polite" className="visually-hidden party-announcer">{announcement}</div>
    </CelebrationContext.Provider>
  );
}
