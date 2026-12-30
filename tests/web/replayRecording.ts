import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

/** The synthetic input of one fixed update, as `ReplayInput` in `phi_engine` reads it. */
export interface ReplayInput {
  axes?: Record<string, number>;
  actions?: Record<string, boolean>;
  mouse_delta?: [number, number];
}

/** The values of a game, as `GameState` in `phi_engine` gives them. */
export interface GameState {
  positions: Record<string, [number, number, number]>;
  positions2d?: Record<string, [number, number]>;
  /** The world affine matrix of each named child with a 3D transform. */
  worldTransforms3d?: Record<string, number[]>;
  lights: Record<string, number>;
  /** The texts of the visible interface layers, in the order of the interface tree. */
  texts: string[];
  /** The values of the bars of the visible interface layers. */
  bars: number[];
  /** The number of entities that share each key. Their values are not in the state. */
  duplicates?: Record<string, number>;
}

/** The entities that the recording keeps of each state. */
export interface RecordedNames {
  positions: string[];
  lights: string[];
}

/** The input and the desktop state of each fixed update, from the first update to the win. */
export interface Recording {
  names: RecordedNames;
  inputs: ReplayInput[];
  states: GameState[];
}

/** The first line has the names, and each other line has one update. */
const readRecording = async (file: string): Promise<Recording> => {
  const path = join(import.meta.dirname, '../replay', file);
  const [header, ...lines] = (await readFile(path, 'utf8')).trimEnd().split('\n');
  const names = JSON.parse(header) as RecordedNames;
  const updates = lines.map((line) => JSON.parse(line) as { input: ReplayInput; state: GameState });
  return {
    names,
    inputs: updates.map(({ input }) => input),
    states: updates.map(({ state }) => state),
  };
};

export const readLampwardenRecording = (): Promise<Recording> => readRecording('lampwarden.jsonl');

export const readJumpBufferRecording = (): Promise<Recording> => readRecording('jump-buffer.jsonl');

export const readPlatformer2dRecording = (): Promise<Recording> =>
  readRecording('platformer-2d.jsonl');

/** The desktop states of a fixture folder, one JSON state on each line of `recording.jsonl`. */
export const readStates = async (folder: string): Promise<GameState[]> =>
  (await readFile(join(folder, 'recording.jsonl'), 'utf8'))
    .trimEnd()
    .split('\n')
    .map((line) => JSON.parse(line) as GameState);
