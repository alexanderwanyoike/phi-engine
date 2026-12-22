import type { SettingsSaveState } from '../settings/SettingsSaveState';
import type { SettingsService } from '../settings/SettingsService';
import type { EngineOutputBus } from './EngineOutputBus';

/** The smallest text scale that the player can select. Rust makes the same check. */
const MIN_TEXT_SCALE = 1;
/** The largest text scale that the player can select. Rust makes the same check. */
const MAX_TEXT_SCALE = 2;
/** The text scale of a game with no saved settings. Rust has the same value. */
const START_TEXT_SCALE = 1;

/**
 * The settings of the player that Rust keeps, so that they stay when the scripts reload or
 * the scene changes.
 */
export class RuntimeSettings implements SettingsService {
  private bus: EngineOutputBus | null = null;

  private textScaleValue = START_TEXT_SCALE;

  /** The scale that a script set in this step, until Rust gives it back in the next step. */
  private pendingTextScale: number | null = null;

  private saveStateValue: SettingsSaveState = { state: 'none' };

  /** Rust gets the commands of a step at its end, so a call at a different time would go away. */
  private inStep = false;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  beginStep(textScale: number, saveState: SettingsSaveState): void {
    this.inStep = true;
    this.textScaleValue = textScale;
    this.pendingTextScale = null;
    this.saveStateValue = saveState;
  }

  endStep(): void {
    this.inStep = false;
  }

  private stepBus(call: string): EngineOutputBus {
    if (!this.bus || !this.inStep) {
      throw new Error(`Use Settings.${call} during a game step, such as in onStart().`);
    }
    return this.bus;
  }

  get textScale(): number {
    return this.pendingTextScale ?? this.textScaleValue;
  }

  set textScale(value: number) {
    if (!Number.isFinite(value) || value < MIN_TEXT_SCALE || value > MAX_TEXT_SCALE) {
      throw new Error(
        `Settings.textScale must be from ${MIN_TEXT_SCALE} to ${MAX_TEXT_SCALE}, not ${value}.`,
      );
    }
    this.stepBus('textScale').setTextScale(value);
    this.pendingTextScale = value;
  }

  get saveState(): SettingsSaveState {
    return this.saveStateValue;
  }

  save(): void {
    this.stepBus('save()').saveSettings();
    this.saveStateValue = { state: 'saving' };
  }

  reset(): void {
    this.stepBus('reset()').resetSettings();
    this.pendingTextScale = START_TEXT_SCALE;
  }
}

export const runtimeSettings = new RuntimeSettings();
