import type { SoundPath } from '../assets/SoundPath';

export interface AudioBusWire {
  name: string;
  volume: number;
  muted: boolean;
}

/** The master volume and the buses. Rust sends them in the first step and after a change. */
export interface AudioWire {
  volume: number;
  buses: AudioBusWire[];
}

export interface PlaySoundWire {
  path: SoundPath;
  volume: number;
  loop: boolean;
  bus: string | null;
}

/** A missing volume or muted keeps that value. */
export interface SetBusWire {
  bus: string;
  volume?: number;
  muted?: boolean;
  seconds: number;
}
