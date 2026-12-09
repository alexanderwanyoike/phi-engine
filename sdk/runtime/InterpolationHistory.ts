import { Vector3 } from '../math/Vector3';
import { Body } from '../physics/Body';
import { CharacterBody3D } from '../physics/CharacterBody3D';
import { Collider2D } from '../physics/Collider2D';
import { Collider3D } from '../physics/Collider3D';
import type { RuntimeEntity } from './RuntimeEntity';

export interface WireInterpolatedPose3D {
  id: number;
  previous_position: [number, number, number];
  current_position: [number, number, number];
}

function interpolate(previous: number, current: number, fraction: number): number {
  const a = Math.fround(previous);
  const b = Math.fround(current);
  if (a === b) return b;
  const step = Math.fround(fraction);
  const remainder = Math.fround(1 - step);
  return Math.fround(Math.fround(a * remainder) + Math.fround(b * step));
}

export class InterpolationHistory {
  private readonly poses = new Map<number, WireInterpolatedPose3D>();

  private active = true;

  get enabled(): boolean {
    return this.active;
  }

  sync(poses: readonly WireInterpolatedPose3D[], enabled: boolean): void {
    this.active = enabled;
    this.poses.clear();
    for (const pose of poses) this.poses.set(pose.id, pose);
  }

  canInterpolate(
    entity: RuntimeEntity | undefined,
    isPendingSpawn: (id: number) => boolean,
  ): entity is RuntimeEntity {
    if (
      !entity?.isAlive ||
      entity.parent !== null ||
      entity.get(Collider2D) ||
      (!entity.hasTransform3d && !entity.get(Collider3D))
    )
      return false;
    const body = entity.get(Body);
    const moving =
      (body !== null && body.kind !== 'static') || entity.get(CharacterBody3D) !== null;
    return moving && (this.poses.has(entity.id) || isPendingSpawn(entity.id));
  }

  reset(id: number, position: Vector3): void {
    const value = position.toArray();
    this.poses.set(id, { id, previous_position: value, current_position: value });
  }

  position(id: number, fraction: number): Vector3 | null {
    const pose = this.poses.get(id);
    if (!pose) return null;
    const prev = pose.previous_position;
    const current = pose.current_position;
    return new Vector3(
      interpolate(prev[0], current[0], fraction),
      interpolate(prev[1], current[1], fraction),
      interpolate(prev[2], current[2], fraction),
    );
  }
}
