// The types of the bindings that wasm-bindgen writes for crates/phi_web. The build does not
// write them, so this file gives them to the type check of loader.js.

export interface GameFiles {
  /** The text of phi.toml. */
  manifest: string;
  /** The text of each scene by project path, with the entry scene. */
  scenes: Record<string, string>;
  /** The text of each prefab by project path. */
  prefabs: Record<string, string>;
  /** The bytes of each font file of `[ui] fonts` by project path. */
  fonts: Record<string, Uint8Array>;
  assets: string[];
}

export type ErrorKind = 'missing-file' | 'no-graphics' | 'script' | 'engine';

export interface GameError extends Error {
  kind: ErrorKind;
}

export interface GameCallbacks {
  /** Gets an error that stops the game after the start. */
  onError(error: GameError): void;
}

export interface GameHandle {
  stop(): void;
  capturedKeys(): string[];
}

/** Starts a game in the canvas. The page must run the script bundle of the game before. */
export function start(
  canvas: HTMLCanvasElement,
  files: GameFiles,
  callbacks: GameCallbacks,
): Promise<GameHandle>;

/**
 * Shows the lines of the engine down to this level: `warn` (the default), `info`, `debug` or
 * `trace`. An unknown name gives a warning, and the level does not change.
 */
export function setLogLevel(name: string): void;

/** Compiles the engine from the bytes of phi_web_bg.wasm. */
export default function init(options: { module_or_path: BufferSource }): Promise<unknown>;
