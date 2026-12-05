import type { Sticker } from "../api/games.types";
import { Panel } from "../ui/Panel";

const STICKER_TONES = ["salmon", "sky", "mint", "butter", "lilac", "pink"];

function StickerBadge({ sticker, index }: { sticker: Sticker; index: number }) {
  const isEarned = sticker.earned_at !== null;
  const tone = isEarned ? `tone-${STICKER_TONES[index % STICKER_TONES.length]}` : "sticker-locked";
  return (
    <li className={`sticker ${tone}`} aria-label={isEarned ? `${sticker.title}: earned` : `${sticker.title}: ${sticker.hint}`}>
      <span className="sticker-title">{sticker.title}</span>
      {!isEarned && <span className="sticker-hint">{sticker.hint}</span>}
    </li>
  );
}

export function StickerBook({ stickers }: { stickers: Sticker[] }) {
  const earned = stickers.filter((sticker) => sticker.earned_at !== null).length;
  return (
    <Panel title="Sticker book" tone="pink" count={earned}>
      <ul className="sticker-book" aria-label="Stickers">
        {stickers.map((sticker, index) => <StickerBadge key={sticker.key} sticker={sticker} index={index} />)}
      </ul>
      <p className="muted">Stickers belong to the whole household and are never taken away.</p>
    </Panel>
  );
}
