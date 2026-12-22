import { SaveFile } from 'phi-engine/save';

export interface Records {
  highestLevel: number;
  bestSeconds: number[];
  hints: boolean;
}

/** The example of docs/SCRIPTING.md (Change the form of the data). */
export const RecordsFile = SaveFile.define<Records>('records', {
  version: 3,
  defaults: { highestLevel: 1, bestSeconds: [], hints: true },
  upgrades: {
    // Version 1 had the name `level`.
    2: ({ level, ...old }) => ({ ...old, highestLevel: level }),
    // Version 2 had only the best time of all levels.
    3: ({ best, ...old }) => ({ ...old, bestSeconds: typeof best === 'number' ? [best] : [] }),
  },
});
