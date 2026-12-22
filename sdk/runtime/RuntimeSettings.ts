import type { SettingsService } from '../settings/SettingsService';
import type { EngineOutputBus } from './EngineOutputBus';

/** The smallest text scale that the player can select. Rust makes the same check. */
const MIN_TEXT_SCALE = 1;
/** The largest text scale that the player can select. Rust makes the same check. */
const MAX_TEXT_SCALE = 2;

/**
 * The settings of the player that Rust keeps, so that they stay when the scripts reload or
 * the scene changes.
 */
export class RuntimeSettings implements SettingsService {
  private bus: EngineOutputBus | null = null;

  private textScaleValue = 1;

  /** The scale that a script set in this step, until Rust gives it back in the next step. */
  private pendingTextScale: number | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  sync(textScale: number): void {
    this.textScaleValue = textScale;
    this.pendingTextScale = null;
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
    this.pendingTextScale = value;
    this.bus?.setTextScale(value);
  }
}

export const runtimeSettings = new RuntimeSettings();
