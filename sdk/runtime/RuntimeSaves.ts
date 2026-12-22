import type { SaveFile } from '../save/SaveFile';
import type { SaveFileOptions } from '../save/SaveFileOptions';
import type { SaveFileService } from '../save/SaveFileService';
import type { EngineOutputBus } from './EngineOutputBus';
import type { SavesWire } from './SavesWire';
import { RuntimeSaveFile } from './RuntimeSaveFile';
import { SaveSlots } from './SaveSlots';

const MAIN_SLOT = 'main';

export class RuntimeSaves implements SaveFileService {
  private output: EngineOutputBus | null = null;

  private readonly stepSlots = new SaveSlots();

  /** False until the first step data, so that a call when a module loads does not see no saves. */
  private synced = false;

  attach(output: EngineOutputBus): void {
    this.output = output;
  }

  sync(saves: SavesWire | undefined): void {
    this.synced = true;
    this.stepSlots.sync(saves);
  }

  /** A save needs the step data and a runtime that runs the game steps. */
  private checkStep(): EngineOutputBus {
    if (!this.output || !this.synced) {
      throw new Error('Use SaveFile during a game step, such as in onStart().');
    }
    return this.output;
  }

  get commands(): EngineOutputBus {
    return this.checkStep();
  }

  get slots(): SaveSlots {
    this.checkStep();
    return this.stepSlots;
  }

  slotNames(file: string): string[] {
    return this.slots
      .all()
      .filter((slot) => slot.file === file)
      .map((slot) => slot.slot)
      .sort();
  }

  define<T extends object>(name: string, options: SaveFileOptions<T>): SaveFile<T> {
    const { version } = options;
    const definition = { name, version, defaults: JSON.stringify(options.defaults) };
    return new RuntimeSaveFile<T>(this, definition, MAIN_SLOT);
  }
}

export const runtimeSaves = new RuntimeSaves();
