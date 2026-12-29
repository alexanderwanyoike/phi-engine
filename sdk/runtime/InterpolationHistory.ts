import { engineData, startedRigPart } from './internal';
import type { InterpolationSpace } from './InterpolationSpace';
import type { RuntimeEntity } from './RuntimeEntity';
import type { RuntimeWorld } from './RuntimeWorld';
import { spawnIds } from './StepInputWire';

export interface WireInterpolatedPose<Numbers extends readonly number[]> {
  id: number;
  previous_position: Numbers;
  current_position: Numbers;
}

export type WireInterpolatedPose2D = WireInterpolatedPose<[number, number]>;

export type WireInterpolatedPose3D = WireInterpolatedPose<[number, number, number]>;

function interpolate(previous: number, current: number, fraction: number): number {
  const a = Math.fround(previous);
  const b = Math.fround(current);
  if (a === b) return b;
  const step = Math.fround(fraction);
  const remainder = Math.fround(1 - step);
  return Math.fround(Math.fround(a * remainder) + Math.fround(b * step));
}

/** The last two fixed positions of each moving root body of one dimension. */
export class InterpolationHistory<Position, Numbers extends readonly number[]> {
  private readonly poses = new Map<number, WireInterpolatedPose<Numbers>>();

  private enabled = true;

  constructor(
    private readonly world: RuntimeWorld,
    private readonly space: InterpolationSpace<Position, Numbers>,
  ) {}

  sync(poses: readonly WireInterpolatedPose<Numbers>[], enabled: boolean): void {
    this.enabled = enabled;
    this.poses.clear();
    for (const pose of poses) this.poses.set(pose.id, pose);
  }

  canInterpolate(entity: RuntimeEntity | undefined): entity is RuntimeEntity {
    if (!entity?.isAlive || entity.parent !== null || !this.space.hasMovingBody(entity)) {
      return false;
    }
    return (
      this.poses.has(entity.id) ||
      this.world.pendingSpawns.some((command) => spawnIds(command).includes(entity.id))
    );
  }

  /**
   * Finds out if a script can teleport the entity. This is the rule of `can_teleport_2d` and
   * `can_teleport_3d` in `phi_scene`, on the values of the script.
   */
  canReset(entity: RuntimeEntity | undefined): entity is RuntimeEntity {
    if (!entity?.isAlive || !this.space.hasMovingBody(entity)) return false;
    const { body, characterBody, joint } = entity[engineData];
    if (entity.parent === null || characterBody || entity[startedRigPart]) return true;
    return body?.kind === 'dynamic' && joint?.enabled === true;
  }

  /** The position that the renderer shows at the fraction, or null. */
  shownPosition(id: number, fraction: number): Position | null {
    const entity = this.world.sync.entities.get(id);
    if (!this.canInterpolate(entity)) return null;
    // A failed step can leave a move in the queue after its comparison snapshot changed.
    if (!this.enabled && this.space.hasPendingPosition(this.world.sync, entity)) {
      return this.space.positionOf(entity);
    }
    return this.blend(id, this.enabled ? fraction : 1) ?? this.space.positionOf(entity);
  }

  /**
   * Sets both poses of a root body to the current position. A body below a parent has no poses
   * here. Gives false for an entity that cannot teleport.
   */
  reset(id: number): boolean {
    const entity = this.world.sync.entities.get(id);
    if (!this.canReset(entity)) return false;
    if (entity.parent !== null) return true;
    const numbers = this.space.numbersOf(this.space.positionOf(entity));
    this.poses.set(id, { id, previous_position: numbers, current_position: numbers });
    return true;
  }

  private blend(id: number, fraction: number): Position | null {
    const pose = this.poses.get(id);
    if (!pose) return null;
    const { previous_position: previous, current_position: current } = pose;
    return this.space.makePosition((axis) => interpolate(previous[axis], current[axis], fraction));
  }
}
