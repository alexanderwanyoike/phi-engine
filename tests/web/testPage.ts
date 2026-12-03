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

/** A game that only the test hooks step. */
export interface SteppedGame extends GameHandle {
  stepFixed(input: ReplayInput): Promise<void>;
  state(): Promise<GameState>;
}

/** What `page/index.html` gives the tests on `window.phi`. */
export interface TestPage {
  start(
    canvas: HTMLCanvasElement,
    files: GameFiles,
    callbacks: { onError(error: GameError): void },
  ): Promise<GameHandle>;
  /** Only the page with `?hooks` has it. */
  startStepped?(
    canvas: HTMLCanvasElement,
    files: GameFiles,
    callbacks: { onError(error: GameError): void },
  ): Promise<SteppedGame>;
  canvas: HTMLCanvasElement;
  lampwarden(): Promise<GameFiles>;
}

declare global {
  interface Window {
    phi: TestPage;
  }
}
