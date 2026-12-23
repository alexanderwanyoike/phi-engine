import { SaveFile } from 'phi-engine/save';

export interface Levels {
  highestLevel: number;
}

export const LevelsFile = SaveFile.define<Levels>('levels', {
  version: 2,
  defaults: { highestLevel: 1 },
  upgrades: {
    // Version 1 had the name `level`.
    2: ({ level, ...old }) => ({ ...old, highestLevel: level }),
  },
});
