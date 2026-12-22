import type { SaveUpgrades } from '../save/SaveUpgrades';

/** A save that the scripts defined. */
export interface SaveDefinition {
  readonly name: string;
  readonly version: number;
  /** The defaults as JSON text, so that each load gives a new copy. */
  readonly defaults: string;
  readonly upgrades: SaveUpgrades;
}
