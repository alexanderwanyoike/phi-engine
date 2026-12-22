import { SaveFile, type SavedFields } from 'phi-engine/save';

export interface Journey {
  route: string;
  coins: number;
}

/** A fault of the game in one of its upgrade steps, and the steps that ran. */
export const steps: { faulty: number; fault: string; ran: number[] } = {
  faulty: 0,
  fault: '',
  ran: [],
};

function fail(): SavedFields {
  switch (steps.fault) {
    case 'gives nothing':
      return undefined as unknown as SavedFields;
    case 'uses its save':
      return { ...JourneyFile.load() };
    case 'cuts an emoji':
      throw new Error(`No route for ${'🚀'.slice(0, 1)}.`);
    default:
      throw new Error('The route has no end.');
  }
}

function upgrade(step: number, old: SavedFields): SavedFields {
  steps.ran.push(step);
  if (step === steps.faulty) return fail();
  return { ...old, route: `${String(old['route'])} ${step}` };
}

export const JourneyFile = SaveFile.define<Journey>('journey', {
  version: 3,
  defaults: { route: 'start', coins: 5 },
  upgrades: {
    2: (old) => upgrade(2, old),
    3: (old) => upgrade(3, old),
  },
});
