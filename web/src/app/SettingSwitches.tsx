import { useState } from "react";
import { gamesApi } from "../api/games";
import { announceGamesChanged, useProgress } from "../games/useProgress";
import { useCelebrations } from "../motion/CelebrationProvider";
import { Switch } from "../ui/Switch";

interface SettingSwitchProps {
  label: string;
  detail: string;
  isOn: boolean;
  onChange: (isOn: boolean) => void;
}

function SettingSwitch({ label, detail, isOn, onChange }: SettingSwitchProps) {
  return (
    <div className="sheet-link sound-setting">
      <span>{label} <span className="muted">{detail}</span></span>
      <Switch label={label} isOn={isOn} onChange={onChange} />
    </div>
  );
}

export function SoundSwitch() {
  const { sounds } = useCelebrations();
  const [isOn, setIsOn] = useState(!sounds.isMuted());
  const change = (next: boolean) => {
    sounds.setMuted(!next);
    setIsOn(next);
    if (next) sounds.play("chime");
  };
  return <SettingSwitch label="Sounds" detail="Little pops and cheers" isOn={isOn} onChange={change} />;
}

export function GamesSwitch() {
  const progress = useProgress();
  if (!progress.value) return null;
  const change = async (next: boolean) => {
    await gamesApi.showGames(next);
    announceGamesChanged();
  };
  return <SettingSwitch label="Games" detail="Streak, team goal, stickers" isOn={progress.value.games_shown} onChange={change} />;
}
