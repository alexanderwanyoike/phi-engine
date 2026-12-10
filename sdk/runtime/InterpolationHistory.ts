import { Vector3 } from '../math/Vector3';
import { engineData } from './internal';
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

  private flat: Float64Array | null = null;

  private readonly flatIndex = new Map<number, number>();

  private active = true;

  get enabled(): boolean {
    return this.active;
  }

  sync(poses: readonly WireInterpolatedPose3D[], enabled: boolean): void {
    this.active = enabled;
    this.flat = null;
    if (this.flatIndex.size > 0) this.flatIndex.clear();
    if (this.poses.size > 0) this.poses.clear();
    for (let i = 0; i < poses.length; i += 1) {
      const pose = poses[i];
      this.poses.set(pose.id, pose);
    }
  }

  syncFlat(flat: Float64Array, enabled: boolean): void {
    this.active = enabled;
    this.flat = flat;
    if (this.poses.size > 0) this.poses.clear();
    this.flatIndex.clear();
    for (let i = 0; i < flat.length; i += 7) {
      this.flatIndex.set(flat[i], i);
    }
  }

  canInterpolate(
    entity: RuntimeEntity | undefined,
    isPendingSpawn: (id: number) => boolean,
  ): entity is RuntimeEntity {
    if (!entity?.isAlive || entity.parent !== null) return false;
    const data = entity[engineData];
    if (data.collider2d || (!entity.hasTransform3d && !data.collider3d)) return false;
    const { body } = data;
    const moving = (body !== null && body.kind !== 'static') || data.characterBody !== null;
    return (
      moving &&
      (this.poses.has(entity.id) || this.flatIndex.has(entity.id) || isPendingSpawn(entity.id))
    );
  }

  reset(id: number, position: Vector3): void {
    const value = position.toArray();
    this.flatIndex.delete(id);
    this.poses.set(id, { id, previous_position: value, current_position: value });
  }

  position(id: number, fraction: number): Vector3 | null {
    const pose = this.poses.get(id);
    if (pose) {
      const prev = pose.previous_position;
      const current = pose.current_position;
      return new Vector3(
        interpolate(prev[0], current[0], fraction),
        interpolate(prev[1], current[1], fraction),
        interpolate(prev[2], current[2], fraction),
      );
    }
    if (this.flat) {
      const base = this.flatIndex.get(id);
      if (base !== undefined) {
        const f = this.flat;
        return new Vector3(
          interpolate(f[base + 1], f[base + 4], fraction),
          interpolate(f[base + 2], f[base + 5], fraction),
          interpolate(f[base + 3], f[base + 6], fraction),
        );
      }
    }
    return null;
  }
}
