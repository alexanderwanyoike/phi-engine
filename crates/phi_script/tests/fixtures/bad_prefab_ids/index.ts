import { registerComponents } from 'phi-engine/scene';

registerComponents({});
const bridge = globalThis as typeof globalThis & { __phiStep: (payload: string) => string };
bridge.__phiStep = () =>
  JSON.stringify([
    { op: 'spawn_prefab', path: 'prefabs/room.pfb', local_ids: [-1], parent: null },
  ]);
