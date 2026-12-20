import { Environment } from 'phi-engine/render';

// This project has no phi-names.d.ts, so no material path is valid, and the gradient still is.
Environment.set({ sky: 'gradient' });

// @ts-expect-error Without phi-names.d.ts, no material is a sky material.
Environment.set({ sky: { material: 'assets/materials/storm-sky.mat' } });
