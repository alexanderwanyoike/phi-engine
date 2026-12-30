import type { SettingsSaveState } from '../settings/SettingsSaveState';
import type { SettingsService } from '../settings/SettingsService';
import { stepBus } from './StepBus';

/** The smallest text scale that the player can select. Rust makes the same check. */
const MIN_TEXT_SCALE = 1;
/** The largest text scale that the player can select. Rust makes the same check. */
const MAX_TEXT_SCALE = 2;
/** The text scale of a game with no saved settings. Rust has the same value. */
const START_TEXT_SCALE = 1;
/** The smallest vibration strength, which is off. Rust makes the same check. */
const MIN_VIBRATION = 0;
/** The largest vibration strength. Rust makes the same check. */
const MAX_VIBRATION = 1;
/** The vibration strength of a game with no saved settings. Rust has the same value. */
export const START_VIBRATION = 1;

/**
 * The settings of the player that Rust keeps, so that they stay when the scripts reload or
 * the scene changes.
 */
export class RuntimeSettings implements SettingsService {
  private textScaleValue = START_TEXT_SCALE;

  /** The scale that a script set in this step, until Rust gives it back in the next step. */
  private pendingTextScale: number | null = null;

  private vibrationValue = START_VIBRATION;

  /** The strength that a script set in this step, until Rust gives it back in the next step. */
  private pendingVibration: number | null = null;

  private saveStateValue: SettingsSaveState = { state: 'none' };

  sync(textScale: number, vibration: number, saveState: SettingsSaveState): void {
    this.textScaleValue = textScale;
    this.pendingTextScale = null;
    this.vibrationValue = vibration;
    this.pendingVibration = null;
    this.saveStateValue = saveState;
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
    stepBus.outputFor('Settings.textScale').setTextScale(value);
    this.pendingTextScale = value;
  }

  get vibration(): number {
    return this.pendingVibration ?? this.vibrationValue;
  }

  set vibration(value: number) {
    if (!Number.isFinite(value) || value < MIN_VIBRATION || value > MAX_VIBRATION) {
      throw new Error(
        `Settings.vibration must be from ${MIN_VIBRATION} to ${MAX_VIBRATION}, not ${value}.`,
      );
    }
    stepBus.outputFor('Settings.vibration').setVibration(value);
    this.pendingVibration = value;
  }

  get saveState(): SettingsSaveState {
    return this.saveStateValue;
  }

  save(): void {
    stepBus.outputFor('Settings.save()').saveSettings();
    this.saveStateValue = { state: 'saving' };
  }

  reset(): void {
    stepBus.outputFor('Settings.reset()').resetSettings();
    this.pendingTextScale = START_TEXT_SCALE;
    this.pendingVibration = START_VIBRATION;
  }
}

export const runtimeSettings = new RuntimeSettings();
