import type { SaveUpgrades } from './SaveUpgrades';

export interface SaveFileOptions<T extends object> {
  /** The version of the form of the data, from 1. */
  readonly version: number;
  /** The data of a slot with no save. Data that has no such top-level field gets it from here. */
  readonly defaults: T;
  /** One step for each version from 2. An older save goes through its steps in order. */
  readonly upgrades?: SaveUpgrades;
}
