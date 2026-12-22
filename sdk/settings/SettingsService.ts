import type { SettingsSaveState } from './SettingsSaveState';

/** The settings of the player. They are for all scenes, and a script reload does not change them. */
export interface SettingsService {
  /**
   * The text size that the player selects, from 1 to 2. All text in the interface grows by
   * this scale. A menu, such as a `Choice` of 100%, 150% and 200%, sets it.
   */
  textScale: number;
  /** The state of the last save, such as `saving`. */
  readonly saveState: SettingsSaveState;
  /**
   * Saves all settings of the player, also the display and the graphics. The next start of the
   * game uses them. A change with no save is only for this run. In a browser, the page saves the
   * text size and the graphics, and not the display.
   */
  save(): void;
  /**
   * Gives each setting the value that the game has with no saved settings. It does not save them.
   * A new window mode, window size or monitor goes back after 15 seconds with no confirm.
   */
  reset(): void;
}
