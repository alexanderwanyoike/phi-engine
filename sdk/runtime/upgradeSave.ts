import type { SavedFields } from '../save/SavedFields';
import type { SaveDefinition } from './SaveDefinition';
import type { SaveDataWire } from './SavesWire';

/** Gives the JSON text of old data after each step up to the version of the game. */
export function upgradeSave({ version, upgrades }: SaveDefinition, save: SaveDataWire): string {
  let fields = JSON.parse(save.data) as SavedFields;
  for (let step = save.version + 1; step <= version; step += 1) {
    fields = upgrades[step](fields);
  }
  return JSON.stringify(fields);
}
