import type { SaveFile } from '../save/SaveFile';
import type { SaveFileOptions } from '../save/SaveFileOptions';
import type { SaveFileService } from '../save/SaveFileService';
import type { SaveUpgrades } from '../save/SaveUpgrades';
import type { EngineOutputBus } from './EngineOutputBus';
import type { SaveDefinition } from './SaveDefinition';
import type { SaveDataWire, SavesWire } from './SavesWire';
import { checkRequiredOptions } from './checkOptions';
import { checkSaveName } from './checkSaveName';
import { checkSaveNameCase } from './checkSaveNameCase';
import { checkUpgrades } from './checkUpgrades';
import { describeOption } from './describeOption';
import { RuntimeSaveFile } from './RuntimeSaveFile';
import { SaveSlots } from './SaveSlots';
import { saveText } from './saveText';
import { upgradeSave } from './upgradeSave';

const MAIN_SLOT = 'main';
const OPTIONS = ['version', 'defaults', 'upgrades'] as const;
const OPTIONS_EXAMPLE = '{ version: 1, defaults: { level: 1 } }';
/** The version is a `u32` in Rust. */
const MAX_VERSION = 0xffffffff;

function checkVersion(name: string, version: unknown): void {
  if (typeof version === 'number' && version < 1) {
    throw new RangeError(`SaveFile '${name}' needs a version of 1 or more. It got ${version}.`);
  }
  if (!Number.isInteger(version) || Number(version) > MAX_VERSION) {
    throw new RangeError(
      `SaveFile '${name}' needs a whole number as its version, such as 1. It got ${describeOption(version)}.`,
    );
  }
}

/** Two checked objects of one version have the same step numbers. */
function haveSameSteps(first: SaveUpgrades, second: SaveUpgrades): boolean {
  return Object.keys(first).every((step) => first[Number(step)] === second[Number(step)]);
}

export class RuntimeSaves implements SaveFileService {
  private output: EngineOutputBus | null = null;

  private readonly stepSlots = new SaveSlots();

  private readonly definitions = new Map<string, SaveDefinition>();

  /** Rust gets the saves of a step at its end, so a save at a different time would go away. */
  private inStep = false;

  private inUpgrade = false;

  private readonly logged = new Set<string>();

  attach(output: EngineOutputBus): void {
    this.output = output;
  }

  beginStep(saves: SavesWire | undefined): void {
    this.inStep = true;
    this.stepSlots.sync(saves);
  }

  endStep(): void {
    this.inStep = false;
  }

  private checkStep(): EngineOutputBus {
    if (!this.output || !this.inStep) {
      throw new Error('Use SaveFile during a game step, such as in onStart().');
    }
    if (this.inUpgrade) {
      throw new Error('An upgrade step cannot use a SaveFile. It gets all data in `old`.');
    }
    return this.output;
  }

  /** A step that loads its own save would start the same upgrade again, with no end. */
  upgrade(definition: SaveDefinition, save: SaveDataWire): string {
    this.inUpgrade = true;
    try {
      return upgradeSave(definition, save);
    } finally {
      this.inUpgrade = false;
    }
  }

  get commands(): EngineOutputBus {
    return this.checkStep();
  }

  get slots(): SaveSlots {
    this.checkStep();
    return this.stepSlots;
  }

  /** A game can read the state of a slot in each frame. */
  logOnce(message: string): void {
    if (this.logged.has(message)) return;
    this.logged.add(message);
    this.commands.log(message);
  }

  slotNames(file: string): string[] {
    checkSaveNameCase(file, this.slots.files);
    return this.slots
      .all()
      .filter((slot) => slot.file === file)
      .map((slot) => slot.slot)
      .sort();
  }

  define<T extends object>(name: string, options: SaveFileOptions<T>): SaveFile<T> {
    checkSaveName('SaveFile.define', name, 'progress');
    checkRequiredOptions('SaveFile.define', options, OPTIONS, OPTIONS_EXAMPLE);
    checkSaveNameCase(name, [...this.definitions.keys()]);
    const { version } = options;
    checkVersion(name, version);
    const upgrades = checkUpgrades(name, version, options.upgrades ?? {});
    const defaults = saveText(`SaveFile '${name}' cannot have the default`, options.defaults);
    const old = this.definitions.get(name);
    const isSame =
      old?.version === version &&
      old.defaults === defaults &&
      haveSameSteps(old.upgrades, upgrades);
    if (old && !isSame) {
      throw new Error(
        `SaveFile.define got the name '${name}' two times with different options. Define it in one module, and import it from there.`,
      );
    }
    const definition = { name, version, defaults, upgrades };
    this.definitions.set(name, definition);
    return new RuntimeSaveFile<T>(this, definition, MAIN_SLOT);
  }
}

export const runtimeSaves = new RuntimeSaves();
