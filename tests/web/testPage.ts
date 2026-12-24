import type { GameState, ReplayInput } from './replayRecording';

/**
 * The most fixed updates that a test steps while it waits for a sound file to arrive, decode and
 * play.
 */
export const MOST_STEPS_FOR_A_SOUND = 600;

/** The error that `start()` rejects with, and that `onError` gets. */
export interface GameError extends Error {
  kind: 'missing-file' | 'no-graphics' | 'script' | 'engine';
}

export interface GameFiles {
  manifest: string;
  scenes: Record<string, string>;
  prefabs: Record<string, string>;
  /** The bytes of each font file of `[ui] fonts` by project path. */
  fonts?: Record<string, Uint8Array>;
  assets: string[];
}

export interface GameHandle {
  stop(): void;
  capturedKeys(): string[];
}

/** A bus of `[audio.buses]`, as the `audio.state` tool gives it. */
export interface AudioBusState {
  name: string;
  volume: number;
  muted: boolean;
  fade: { to: number; seconds_left: number } | null;
}

/** A sound of the mixer, as the `audio.state` tool gives it. */
export interface AudioSoundState {
  id: number;
  path: string | null;
  bus: string | null;
  volume: number;
  output_volume: number;
  state: 'waiting' | 'playing' | 'stopping';
  loop: boolean;
  seconds: number;
}

/** The audio mix, as the `audio.state` tool gives it. */
export interface AudioState {
  output: 'device' | 'waiting_for_press' | 'none';
  volume: number;
  buses: AudioBusState[];
  sounds: AudioSoundState[];
}

/** The replay state and the audio state of the test game. */
export interface HookedState extends GameState {
  audio: {
    hardware_available: boolean;
    total_played: number;
    last_sound: string | null;
    last_sound_seconds: number | null;
  };
}

/** A game of the engine with the test hooks. */
export interface HookedGame extends GameHandle {
  readAsset(path: string): Promise<Uint8Array>;
  /** Holds the next load of this file of the game. It rejects for a file that is loaded already. */
  holdAsset(path: string): Promise<void>;
  stepFixed(input: ReplayInput): Promise<void>;
  state(): Promise<HookedState>;
  audioState(): Promise<AudioState>;
  /** The file frames that each pulled Ogg passed, over all passes of a loop. */
  pulledFrames(): Promise<number[]>;
  /** A PNG file of the frame from the renderer. */
  capture(): Promise<Uint8Array>;
}

/** The saves of one game in this page, from the engine with the test hooks. */
export interface TestStorage {
  /** The JSON text of the data, or the state if there is no data for the game. */
  load(slot: string): string;
  /** Saves the JSON text, and gives the state of the save. */
  save(slot: string, data: string): string;
}

/** What `page/index.html` gives the tests on `window.phi`. */
export interface TestPage {
  start(
    canvas: HTMLCanvasElement,
    files: GameFiles,
    callbacks: { onError(error: GameError): void },
  ): Promise<GameHandle>;
  startStepped(
    canvas: HTMLCanvasElement,
    files: GameFiles,
    callbacks: { onError(error: GameError): void },
  ): Promise<HookedGame>;
  /**
   * Starts Lampwarden with `startStepped`. The page must load the engine with test hooks.
   * A script error throws.
   */
  steppedLampwarden(): Promise<HookedGame>;
  steppedJumpBuffer(): Promise<HookedGame>;
  steppedGame(files: GameFiles): Promise<HookedGame>;
  /** Opens the saves of the game with this name. */
  TestStorage: new (game: string) => TestStorage;
  canvas: HTMLCanvasElement;
  lampwarden(): Promise<GameFiles>;
  /** The memory of the engine. It grows and never shrinks. */
  memory: WebAssembly.Memory;
}

declare global {
  interface Window {
    phi: TestPage;
    mouseLook: HookedGame;
  }
}
