export interface SettingsService {
  /**
   * The text size that the player selects, from 1 to 2. All text in the interface grows by
   * this scale. A menu, such as a `Choice` of 100%, 150% and 200%, sets it.
   */
  textScale: number;
}
