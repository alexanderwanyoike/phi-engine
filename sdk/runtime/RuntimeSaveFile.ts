import type { SaveFile } from '../save/SaveFile';
import type { SaveState } from '../save/SaveState';
import type { SaveDefinition } from './SaveDefinition';
import type { SaveSlotWire } from './SavesWire';
import { checkSaveName } from './checkSaveName';
import { checkSaveNameCase } from './checkSaveNameCase';
import { replaceHalfCharacters } from './replaceHalfCharacters';
import type { RuntimeSaves } from './RuntimeSaves';
import { saveText } from './saveText';

/** One slot. It keeps no data, so each object of the slot gives the same data. */
export class RuntimeSaveFile<T extends object> implements SaveFile<T> {
  constructor(
    private readonly saves: RuntimeSaves,
    private readonly definition: SaveDefinition,
    readonly slotName: string,
  ) {}

  get name(): string {
    return this.definition.name;
  }

  get slots(): readonly string[] {
    return this.saves.slotNames(this.name);
  }

  get state(): SaveState {
    const slot = this.findCurrent();
    if (!slot) {
      const unseen = this.saves.slots.findUnseen(this.name);
      return unseen ? { state: 'failed', reason: unseen.reason } : { state: 'new' };
    }
    return this.isNewer(slot) ? { state: 'newer' } : slot.state;
  }

  load(): T {
    const slot = this.findCurrent();
    const defaults = JSON.parse(this.definition.defaults) as T;
    if (!slot?.save || this.isNewer(slot)) return defaults;
    const data = JSON.parse(slot.save.data) as T;
    return Array.isArray(data) ? data : { ...defaults, ...data };
  }

  save(value: T): void {
    const slot = this.findCurrent();
    const { name, slotName } = this;
    const { version } = this.definition;
    const data = saveText(`SaveFile '${name}' slot '${slotName}' cannot save`, value);
    this.saves.commands.writeSave({ file: name, slot: slotName, version, data });
    // Rust refuses a save over data that this game cannot read, and logs a warning.
    if (this.takesSaves(slot)) {
      const save = { version, data };
      this.saves.slots.save({ file: name, slot: slotName, state: { state: 'saving' }, save });
    }
  }

  delete(): void {
    this.find();
    this.saves.commands.deleteSave(this.name, this.slotName);
    this.saves.slots.delete(this.name, this.slotName);
  }

  slot(name: string): SaveFile<T> {
    checkSaveName('SaveFile.slot', name, 'pip');
    return new RuntimeSaveFile(this.saves, this.definition, name);
  }

  private find(): SaveSlotWire | null {
    checkSaveNameCase(this.slotName, this.saves.slotNames(this.name));
    return this.saves.slots.find(this.name, this.slotName);
  }

  /** The slot with its data in the form of this version of the game. */
  private findCurrent(): SaveSlotWire | null {
    const slot = this.find();
    if (!slot) return null;
    const current = this.upgrade(slot);
    if (current !== slot) this.saves.slots.replace(current);
    if (current.save && this.isNewer(current)) {
      const { version } = this.definition;
      this.saves.logOnce(
        `SaveFile '${this.name}' slot '${this.slotName}' has data of version ${current.save.version}, and this game has version ${version}. The game gets the defaults, and a save changes nothing.`,
      );
    }
    return current;
  }

  /** Gives the backup, also after its own upgrade, if a step of the game fails. */
  private upgrade(wire: SaveSlotWire): SaveSlotWire {
    const { file, slot, state, save, backup } = wire;
    const { version } = this.definition;
    if (!save || save.version >= version) return wire;
    try {
      const data = this.saves.upgrade(this.definition, save);
      const isLoaded = state.state === 'loaded';
      return { ...wire, state: isLoaded ? { state: 'upgraded' } : state, save: { version, data } };
    } catch (error) {
      const reason = replaceHalfCharacters(String(error));
      this.saves.commands.markSaveDamaged({ file, slot, reason });
      return this.upgrade({ file, slot, ...(backup ?? { state: { state: 'recovered' } }) });
    }
  }

  /** A newer version of the game wrote the data, so this version does not know its form. */
  private isNewer(slot: SaveSlotWire): boolean {
    return slot.save !== undefined && slot.save.version > this.definition.version;
  }

  private takesSaves(slot: SaveSlotWire | null): boolean {
    if (!slot) return this.saves.slots.findUnseen(this.name)?.takes_saves ?? true;
    if (slot.save) return !this.isNewer(slot);
    return slot.state.state === 'recovered';
  }
}
