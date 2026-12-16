import { DetachChild } from './DetachChild';
import { LastPose } from './LastPose';
import { registerComponents } from 'phi-engine/scene';
import { DestroyAfterWorldMove } from './DestroyAfterWorldMove';
import { MoveChild } from './MoveChild';
import { ObserveExternalTree } from './ObserveExternalTree';
import { ReadDetachedRoot } from './ReadDetachedRoot';
import { ReadWorldMove } from './ReadWorldMove';
import { ReadOnDestroy } from './ReadOnDestroy';
import { ReadRetainedChild } from './ReadRetainedChild';
import { ReadWorld } from './ReadWorld';
import { RejectBadWorldMove } from './RejectBadWorldMove';
import { RetryWorld } from './RetryWorld';
import { RetryLocal } from './RetryLocal';

registerComponents({ DetachChild, LastPose, DestroyAfterWorldMove, MoveChild, ObserveExternalTree, ReadDetachedRoot, ReadOnDestroy, ReadRetainedChild, ReadWorld, ReadWorldMove, RejectBadWorldMove, RetryWorld, RetryLocal });

const bridge = globalThis as typeof globalThis & { __phiStep: (payload: string) => string };
const step = bridge.__phiStep;
bridge.__phiStep = (payload) => {
  if (payload.includes('"world_transforms":') || payload.includes('"world_transform2d":') || payload.includes('"world_transform3d":')) {
    throw new Error('Step input still includes world transforms.');
  }
  const { local_transforms: applied, last_step_failed: retry, phase } = JSON.parse(payload) as {
    local_transforms: { id: number }[];
    last_step_failed: boolean;
    phase: string;
  };
  if (phase === 'end_scene' && (globalThis as typeof globalThis & { rejectEnd?: boolean }).rejectEnd) {
    throw new Error('End rejected before cleanup');
  }
  const result = step(payload);
  if (retry) return result;
  const commands = JSON.parse(result) as { op: string; id?: number }[];
  for (const { id } of applied) {
    if (commands.some((command) => command.op === 'sync_entity' && command.id === id)) {
      throw new Error('The scripts sent a local transform back to Rust after it was applied.');
    }
  }
  return result;
};
