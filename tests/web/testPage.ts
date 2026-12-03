import type { GameState, ReplayInput } from './replayRecording';

/** The error that `start()` rejects with, and that `onError` gets. */
export interface GameError extends Error {
  kind: 'missing-file' | 'no-graphics' | 'script' | 'engine';
}

export interface GameFiles {
  manifest: string;
  scenes: Record<string, string>;
}

export interface GameHandle {
  stop(): void;
  capturedKeys(): string[];
}

/** A game of the engine with the test hooks, which the page loads with `?hooks`. */
export interface HookedGame extends GameHandle {
  stepFixed(input: ReplayInput): Promise<void>;
  state(): Promise<GameState>;
  /** A PNG file of the frame, read back from the GPU. */
  capture(): Promise<Uint8Array>;
}

/** What `page/index.html` gives the tests on `window.phi`. */
export interface TestPage {
  start(
    canvas: HTMLCanvasElement,
    files: GameFiles,
    callbacks: { onError(error: GameError): void },
  ): Promise<GameHandle>;
  /**
   * Starts Lampwarden with `startStepped`, which only the engine of the page with `?hooks` has.
   * A script error throws.
   */
  steppedLampwarden(): Promise<HookedGame>;
  canvas: HTMLCanvasElement;
  lampwarden(): Promise<GameFiles>;
}

declare global {
  interface Window {
    phi: TestPage;
  }
}
