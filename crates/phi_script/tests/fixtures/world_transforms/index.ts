import { Component, type Entity, registerComponents } from 'phi-engine/scene';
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

class ReadRemovedChild extends Component {
  private child?: Entity;
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates === 1) this.child = this.entity.findChild('child') ?? undefined;
    if (this.updates === 3 && this.child && !this.child.isAlive) {
      this.transform2d.z = this.child.worldTransform3d.position.x;
    }
  }
}

registerComponents({ DestroyAfterWorldMove, MoveChild, ObserveExternalTree, ReadDetachedRoot, ReadOnDestroy, ReadRemovedChild, ReadRetainedChild, ReadWorld, ReadWorldMove, RejectBadWorldMove, RetryWorld, RetryLocal });

const bridge = globalThis as typeof globalThis & { __phiStep: (payload: string) => string };
const step = bridge.__phiStep;
const freeze = Object.freeze;
let unusedSnapshots = 0;
Object.freeze = (value) => {
  if (value?.position?.x === 7654 && value.scale && value.rotation) unusedSnapshots += 1;
  return freeze(value);
};
bridge.__phiStep = (payload) => {
  const { local_transforms: applied, last_step_failed: retry, world_transforms: updates } = JSON.parse(payload) as {
    local_transforms: { id: number }[];
    last_step_failed: boolean;
    world_transforms: { transform3d?: { x: number } }[];
  };
  if (updates.some((update) => update.transform3d?.x === 7655)) {
    throw new Error('The phase payload included the unread child pose.');
  }
  const result = step(payload);
  if (unusedSnapshots) throw new Error('Built a world snapshot no component read');
  if (retry) return result;
  const commands = JSON.parse(result) as { op: string; id?: number }[];
  for (const { id } of applied) {
    if (commands.some((command) => command.op === 'sync_entity' && command.id === id)) {
      throw new Error('The scripts sent a local transform back to Rust after it was applied.');
    }
  }
  return result;
};
