import { Vector3 } from '../math/Vector3';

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

  sync(poses: readonly WireInterpolatedPose3D[]): void {
    this.poses.clear();
    for (const pose of poses) this.poses.set(pose.id, pose);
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
