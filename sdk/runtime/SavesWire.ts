import type { SaveState } from '../save/SaveState';

export interface SaveDataWire {
  version: number;
  /** The data as JSON text. */
  data: string;
}

export interface SlotIdWire {
  file: string;
  slot: string;
}

export interface WriteSaveWire extends SlotIdWire, SaveDataWire {}

export interface SaveSlotWire extends SlotIdWire {
  state: SaveState;
  /** The data that the game can use. */
  save?: SaveDataWire;
}

/** Slots that are not in the list, because Rust could not look for them. */
export interface UnseenSavesWire {
  /** The save, or `null` for all saves. */
  file: string | null;
  reason: string;
  /** A save stays in memory. If false, Rust refuses it. */
  takes_saves: boolean;
}

export interface SavesWire {
  /** The saves that have a folder, also with no slot. */
  files: string[];
  /** All slots. */
  slots: SlotIdWire[];
  /** The slots that changed. The first step has all slots. */
  changed: SaveSlotWire[];
  unseen: UnseenSavesWire[];
}
