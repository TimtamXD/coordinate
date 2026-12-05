import { soundNotes } from "./soundNotes";
import type { SoundName, SoundNote, SoundPlayer } from "./soundNotes.types";

const MUTED_KEY = "coordinate.sounds-muted";
const SILENCE = 0.001;
const FADE_IN_SECONDS = 0.01;

function playNote(audio: AudioContext, note: SoundNote) {
  const begins = audio.currentTime + note.startSeconds;
  const ends = begins + note.lengthSeconds;
  const oscillator = audio.createOscillator();
  const loudness = audio.createGain();
  oscillator.type = note.wave;
  oscillator.frequency.setValueAtTime(note.hertz, begins);
  if (note.slideToHertz) oscillator.frequency.exponentialRampToValueAtTime(note.slideToHertz, ends);
  loudness.gain.setValueAtTime(0, begins);
  loudness.gain.linearRampToValueAtTime(note.volume, begins + FADE_IN_SECONDS);
  loudness.gain.exponentialRampToValueAtTime(SILENCE, ends);
  oscillator.connect(loudness).connect(audio.destination);
  oscillator.start(begins);
  oscillator.stop(ends + FADE_IN_SECONDS);
}

function readMuted(store: Storage): boolean {
  try {
    return store.getItem(MUTED_KEY) === "yes";
  } catch {
    return false;
  }
}

export function createSoundPlayer(store: Storage, openAudio: () => AudioContext | null): SoundPlayer {
  let isMuted = readMuted(store);
  let audio: AudioContext | null = null;
  return {
    play(name: SoundName) {
      if (isMuted) return;
      audio = audio ?? openAudio();
      if (!audio) return;
      if (audio.state === "suspended") void audio.resume();
      soundNotes(name).forEach((note) => playNote(audio as AudioContext, note));
    },
    isMuted: () => isMuted,
    setMuted(next: boolean) {
      isMuted = next;
      try {
        store.setItem(MUTED_KEY, next ? "yes" : "no");
      } catch {
        return;
      }
    },
  };
}

export function openBrowserAudio(): AudioContext | null {
  try {
    return typeof AudioContext === "undefined" ? null : new AudioContext();
  } catch {
    return null;
  }
}
