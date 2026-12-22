import { runtimeSaves } from '../runtime/RuntimeSaves';
import type { SaveFileService } from './SaveFileService';
import type { SaveState } from './SaveState';

/** One slot of a save, such as the profile of a player. */
export interface SaveFile<T extends object> {
  readonly name: string;
  readonly slotName: string;
  /** The names of the slots of this save that have data, in alphabetical order. */
  readonly slots: readonly string[];
  readonly state: SaveState;
  /** Gives a new copy of the data, or of the defaults when the slot has no data. */
  load(): T;
  /** Replaces the data of the slot. `load()` gives it at once. */
  save(value: T): void;
  delete(): void;
  /** A different slot of the same save. */
  slot(name: string): SaveFile<T>;
}

export const SaveFile: SaveFileService = runtimeSaves;
