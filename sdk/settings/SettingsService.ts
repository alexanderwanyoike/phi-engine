import type { SettingsSaveState } from './SettingsSaveState';

/** The settings of the player. They are for all scenes, and a script reload does not change them. */
export interface SettingsService {
  /**
   * The text size that the player selects, from 1 to 2. All text in the interface grows by
   * this scale. A menu, such as a `Choice` of 100%, 150% and 200%, sets it.
   */
  textScale: number;
  /**
   * The strength of all gamepad vibration that the player selects, from 0 (off) to 1. It
   * multiplies each pulse of `Input.vibrate`, also the pulses that play now. A menu, such as a
   * `Slider` from 0 to 100%, sets it.
   */
  vibration: number;
  /** The state of the last save, such as `saving`. */
  readonly saveState: SettingsSaveState;
  /**
   * Saves all settings of the player, also the volumes, the display and the graphics. The next
   * start of the game uses them. A change with no save is only for this run. In a browser, the page
   * saves only the window mode of the display.
   */
  save(): void;
  /**
   * Gives each setting the value that the game has with no saved settings. It does not save them.
   * The volumes and the display have the new values in the next step.
   * A new window mode, window size or monitor goes back after 15 seconds with no confirm.
   */
  reset(): void;
}
