import type { EngineOutputBus } from '../runtime/EngineOutputBus';

/** The smallest text scale that the player can select. Rust makes the same check. */
const MIN_TEXT_SCALE = 1;
/** The largest text scale that the player can select. Rust makes the same check. */
const MAX_TEXT_SCALE = 2;

/**
 * The settings of the player that Rust keeps, so that they stay when the scripts reload or
 * the scene changes.
 */
export class SettingsService {
  private bus: EngineOutputBus | null = null;

  private textScaleValue = 1;

  /** The scale that a script set in this step, until Rust gives it back in the next step. */
  private pendingTextScale: number | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  /** @internal */
  sync(textScale: number): void {
    this.textScaleValue = textScale;
    this.pendingTextScale = null;
  }

  /**
   * The text size that the player selects, from 1 to 2. All text in the interface grows by
   * this scale. A menu, such as a `Choice` of 100%, 150% and 200%, sets it.
   */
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
