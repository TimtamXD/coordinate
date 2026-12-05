import { SOUND_NAMES, soundNotes } from "../../src/motion/soundNotes";
import { createSoundPlayer } from "../../src/motion/soundPlayer";
import { memoryStore } from "./support/memoryStore";

function recordingAudio() {
  const started: number[] = [];
  const node = () => ({ connect: (next: unknown) => next, gain: { setValueAtTime: vi.fn(), linearRampToValueAtTime: vi.fn(), exponentialRampToValueAtTime: vi.fn() } });
  const audio = {
    currentTime: 0,
    state: "running",
    resume: vi.fn(),
    destination: {},
    createGain: node,
    createOscillator: () => ({
      ...node(),
      type: "sine",
      frequency: { setValueAtTime: (hertz: number) => started.push(hertz), exponentialRampToValueAtTime: vi.fn() },
      start: vi.fn(),
      stop: vi.fn(),
    }),
  };
  return { audio: audio as unknown as AudioContext, started };
}

describe("playful sounds", () => {
  it("keeps every sound short and soft", () => {
    // Act
    const notes = SOUND_NAMES.flatMap((name) => soundNotes(name));

    // Assert
    notes.forEach((note) => {
      expect(note.startSeconds + note.lengthSeconds).toBeLessThanOrEqual(0.7);
      expect(note.volume).toBeLessThanOrEqual(0.25);
    });
  });

  it("plays the all done party as a rising little tune", () => {
    // Act
    const pitches = soundNotes("party").map((note) => note.hertz);

    // Assert
    expect(pitches).toEqual([...pitches].sort((low, high) => low - high));
    expect(pitches.length).toBeGreaterThan(2);
  });

  it("plays sounds until the person mutes them", () => {
    // Arrange
    const { audio, started } = recordingAudio();
    const player = createSoundPlayer(memoryStore(), () => audio);

    // Act
    player.play("pop");

    // Assert
    expect(player.isMuted()).toBe(false);
    expect(started.length).toBeGreaterThan(0);
  });

  it("stays quiet once muted, and remembers it next time", () => {
    // Arrange
    const store = memoryStore();
    const { audio, started } = recordingAudio();
    createSoundPlayer(store, () => audio).setMuted(true);

    // Act
    const nextVisit = createSoundPlayer(store, () => audio);
    nextVisit.play("pop");

    // Assert
    expect(nextVisit.isMuted()).toBe(true);
    expect(started).toHaveLength(0);
  });

  it("does nothing on a browser without sound", () => {
    // Arrange
    const player = createSoundPlayer(memoryStore(), () => null);

    // Act
    const playing = () => player.play("chime");

    // Assert
    expect(playing).not.toThrow();
  });
});
