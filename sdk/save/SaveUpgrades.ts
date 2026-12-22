import type { SavedFields } from './SavedFields';

/** Step 3 gets the data of version 2 and gives the data of version 3. */
export type SaveUpgrades = Readonly<Record<number, (old: SavedFields) => SavedFields>>;
