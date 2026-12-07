import { registerComponents } from 'phi-engine/scene';
import { MoveChild } from './MoveChild';
import { ReadWorld } from './ReadWorld';

registerComponents({ MoveChild, ReadWorld });

const bridge = globalThis as typeof globalThis & { __phiStep: (payload: string) => string };
const step = bridge.__phiStep;
bridge.__phiStep = (payload) => {
  const { local_transforms: applied } = JSON.parse(payload) as {
    local_transforms: { id: number }[];
  };
  const result = step(payload);
  const commands = JSON.parse(result) as { op: string; id?: number }[];
  for (const { id } of applied) {
    if (commands.some((command) => command.op === 'sync_entity' && command.id === id)) {
      throw new Error('The scripts sent a local transform back to Rust after it was applied.');
    }
  }
  return result;
};
