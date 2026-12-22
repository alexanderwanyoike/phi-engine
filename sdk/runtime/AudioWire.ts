import type { SoundPath } from '../assets/SoundPath';

export interface AudioBusWire {
  name: string;
  volume: number;
  muted: boolean;
}

/** A sound of the scripts. A sound that ended is in one step with playing false. */
export interface PlayingSoundWire {
  id: number;
  volume: number;
  playing: boolean;
  /** True during a stop fade, from a script or from a tool. */
  stopping: boolean;
}

/**
 * The master volume, the buses and the sounds of the scripts. Rust sends them in the first step
 * and after a change.
 */
export interface AudioWire {
  volume: number;
  buses: AudioBusWire[];
  sounds: PlayingSoundWire[];
}

export interface PlaySoundWire {
  path: SoundPath;
  volume: number;
  loop: boolean;
  bus: string | null;
  fade_in_seconds: number;
}

/** A missing volume or muted keeps that value. */
export interface SetBusWire {
  bus: string;
  volume?: number;
  muted?: boolean;
  seconds: number;
}
