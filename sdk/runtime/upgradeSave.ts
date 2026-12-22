import type { SavedFields } from '../save/SavedFields';
import type { SaveDefinition } from './SaveDefinition';
import type { SaveDataWire } from './SavesWire';
import { saveText } from './saveText';
import { withoutMissingFields } from './withoutMissingFields';

/** Gives the JSON text of old data after each step up to the version of the game. */
export function upgradeSave({ version, upgrades }: SaveDefinition, save: SaveDataWire): string {
  let { data } = save;
  for (let step = save.version + 1; step <= version; step += 1) {
    try {
      const old = JSON.parse(data) as SavedFields;
      data = saveText('It cannot give', withoutMissingFields(upgrades[step](old)));
    } catch (error) {
      throw new Error(`Upgrade step ${step} failed. ${String(error)}`, { cause: error });
    }
  }
  return data;
}
