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

/** What `page/index.html` gives the tests on `window.phi`. */
export interface TestPage {
  start(
    canvas: HTMLCanvasElement,
    files: GameFiles,
    callbacks: { onError(error: GameError): void },
  ): Promise<GameHandle>;
  canvas: HTMLCanvasElement;
  lampwarden(): Promise<GameFiles>;
}

declare global {
  interface Window {
    phi: TestPage;
  }
}
