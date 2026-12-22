import { SaveFile } from 'phi-engine/save';

export interface Journey {
  route: string;
  coins: number;
}

export const JourneyFile = SaveFile.define<Journey>('journey', {
  version: 3,
  defaults: { route: 'start', coins: 5 },
  upgrades: {
    2: (old) => ({ ...old, route: `${String(old['route'])} 2` }),
    3: (old) => ({ ...old, route: `${String(old['route'])} 3` }),
  },
});
