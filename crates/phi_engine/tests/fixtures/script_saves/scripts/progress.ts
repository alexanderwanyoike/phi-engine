import { SaveFile } from 'phi-engine/save';

export interface Progress {
  level: number;
  times: number[];
}

export const ProgressFile = SaveFile.define<Progress>('progress', {
  version: 1,
  defaults: { level: 1, times: [] },
});
