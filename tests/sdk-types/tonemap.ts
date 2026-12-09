import { PostProcess, type PostProcessPatch, type Tonemap } from 'phi-engine/render';

const choices: Tonemap[] = ['aces', 'pbr_neutral', 'tony_mc_mapface'];
for (const tonemap of choices) {
  const patch: PostProcessPatch = { tonemap };
  PostProcess.set(patch);
}

// @ts-expect-error The tone map choices are a closed set.
PostProcess.set({ tonemap: 'unknown' });

// @ts-expect-error A patch does not take a misspelt field.
PostProcess.set({ toneamp: 'aces' });
