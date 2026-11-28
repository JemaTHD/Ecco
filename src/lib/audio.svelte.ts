// Audio settings: equalizer and gapless playback. Saved locally, applied by the Rust engine.
import { invoke } from "./api";

export const EQ_BANDS = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
export const EQ_MAX_DB = 12;

export interface EqPreset {
  id: string;
  label: string;
  preamp: number;
  gains: number[];
}

// Preamps leave enough headroom that the boosts don't clip.
export const EQ_PRESETS: EqPreset[] = [
  { id: "flat", label: "Plat", preamp: 0, gains: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
  { id: "bass", label: "Basses", preamp: -5, gains: [6, 5, 4, 2, 0, 0, 0, 0, 0, 0] },
  { id: "treble", label: "Aigus", preamp: -5, gains: [0, 0, 0, 0, 0, 1, 2, 4, 5, 6] },
  { id: "vocal", label: "Voix", preamp: -3, gains: [-2, -1, 0, 2, 4, 4, 3, 1, 0, -1] },
  { id: "rock", label: "Rock", preamp: -4, gains: [5, 4, 2, -1, -2, -1, 2, 3, 4, 4] },
  { id: "pop", label: "Pop", preamp: -3, gains: [-1, 1, 3, 4, 3, 0, -1, -1, 1, 2] },
  { id: "electro", label: "Électro", preamp: -4, gains: [5, 4, 1, 0, -2, 1, 0, 2, 4, 5] },
  { id: "hiphop", label: "Hip-hop", preamp: -4, gains: [5, 5, 3, 1, -1, -1, 1, 0, 2, 3] },
  { id: "jazz", label: "Jazz", preamp: -2, gains: [3, 2, 1, 2, -1, -1, 0, 1, 2, 3] },
  { id: "classical", label: "Classique", preamp: -3, gains: [4, 3, 2, 1, -1, -1, 0, 2, 3, 4] },
  { id: "acoustic", label: "Acoustique", preamp: -2, gains: [3, 3, 2, 1, 1, 1, 2, 2, 2, 1] },
  { id: "night", label: "Nuit", preamp: 0, gains: [-4, -3, -1, 0, 1, 1, 0, -1, -2, -3] },
];

const KEY = "ecco.audio";

class AudioSettings {
  eqEnabled = $state(false);
  preamp = $state(0);
  gains = $state<number[]>([...EQ_PRESETS[0].gains]);
  /** Matching preset id, or "custom" once a band was moved by hand. */
  preset = $state("flat");
  gapless = $state(true);

  init() {
    try {
      const s = JSON.parse(localStorage.getItem(KEY) ?? "{}");
      if (typeof s.eqEnabled === "boolean") this.eqEnabled = s.eqEnabled;
      if (typeof s.preamp === "number") this.preamp = s.preamp;
      if (Array.isArray(s.gains) && s.gains.length === EQ_BANDS.length) this.gains = s.gains.map(Number);
      if (typeof s.preset === "string") this.preset = s.preset;
      if (typeof s.gapless === "boolean") this.gapless = s.gapless;
    } catch {}
    this.apply();
  }

  setEnabled(on: boolean) {
    this.eqEnabled = on;
    this.apply();
  }
  usePreset(p: EqPreset) {
    this.preset = p.id;
    this.preamp = p.preamp;
    this.gains = [...p.gains];
    this.apply();
  }
  setGain(band: number, db: number) {
    this.gains[band] = clampDb(db);
    this.preset = "custom";
    this.apply();
  }
  setPreamp(db: number) {
    this.preamp = clampDb(db);
    this.preset = "custom";
    this.apply();
  }
  setGapless(on: boolean) {
    this.gapless = on;
    this.save();
  }

  // Slider drags fire on every pointer move: send at most one update per frame.
  private queued = false;
  private apply() {
    this.save();
    if (this.queued) return;
    this.queued = true;
    requestAnimationFrame(() => {
      this.queued = false;
      invoke("player_eq", {
        settings: { enabled: this.eqEnabled, preamp: this.preamp, gains: [...this.gains] },
      }).catch(() => {});
    });
  }
  private save() {
    try {
      localStorage.setItem(KEY, JSON.stringify({
        eqEnabled: this.eqEnabled, preamp: this.preamp, gains: this.gains,
        preset: this.preset, gapless: this.gapless,
      }));
    } catch {}
  }
}

const clampDb = (v: number) => Math.round(Math.max(-EQ_MAX_DB, Math.min(EQ_MAX_DB, v)) * 2) / 2;

export const audio = new AudioSettings();
