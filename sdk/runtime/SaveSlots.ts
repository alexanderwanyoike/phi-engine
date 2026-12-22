import type { SaveSlotWire, SavesWire, UnseenSavesWire } from './SavesWire';

/** A name has no `/`, so two slots cannot have the same key. */
const slotKey = (file: string, slot: string): string => `${file}/${slot}`;

/** The slots of Rust with the changes that the scripts made in this step. */
export class SaveSlots {
  private rustSlots = new Map<string, SaveSlotWire>();

  /** The slots that a script saved, or deleted (`null`), in this step. */
  private readonly changes = new Map<string, SaveSlotWire | null>();

  private unseen: readonly UnseenSavesWire[] = [];

  /** The saves of the store, also the ones with no slot. */
  files: readonly string[] = [];

  /** Rust now has the changes of the last step, also if that step failed. */
  sync(saves: SavesWire | undefined): void {
    this.changes.clear();
    if (!saves) return;
    const known = new Map(this.rustSlots);
    for (const slot of saves.changed) known.set(slotKey(slot.file, slot.slot), slot);
    this.rustSlots = new Map();
    for (const { file, slot } of saves.slots) {
      const key = slotKey(file, slot);
      const state = known.get(key);
      if (state) this.rustSlots.set(key, state);
    }
    this.unseen = saves.unseen;
    this.files = saves.files;
  }

  find(file: string, slot: string): SaveSlotWire | null {
    const key = slotKey(file, slot);
    const change = this.changes.get(key);
    return change === undefined ? (this.rustSlots.get(key) ?? null) : change;
  }

  /** Tells why Rust does not know if a slot that is not in the list has data. */
  findUnseen(file: string): UnseenSavesWire | null {
    return this.unseen.find((unseen) => unseen.file === null || unseen.file === file) ?? null;
  }

  all(): SaveSlotWire[] {
    const slots = new Map<string, SaveSlotWire | null>([...this.rustSlots, ...this.changes]);
    return [...slots.values()].filter((slot) => slot !== null);
  }

  save(slot: SaveSlotWire): void {
    this.changes.set(slotKey(slot.file, slot.slot), slot);
  }

  /** Keeps upgraded data in the place of the old data, until Rust sends the slot again. */
  replace(slot: SaveSlotWire): void {
    this.rustSlots.set(slotKey(slot.file, slot.slot), slot);
  }

  delete(file: string, slot: string): void {
    this.changes.set(slotKey(file, slot), null);
  }
}
