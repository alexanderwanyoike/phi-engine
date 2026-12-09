import { normalizedQuaternionValues } from '../math/Quaternion';
import type { PrefabSpawnOptions } from '../scene/PrefabSpawnOptions';

function validateNumbers(fields: Record<string, number | undefined>): void {
  for (const [field, value] of Object.entries(fields)) {
    if (value !== undefined && (!Number.isFinite(value) || !Number.isFinite(Math.fround(value)))) {
      throw new RangeError(
        `spawnPrefab needs ${field} to be a finite engine number, such as 1. It got ${value}.`,
      );
    }
  }
}

export function validatePrefabTransforms({ transform2d, transform3d }: PrefabSpawnOptions): void {
  if (transform2d) {
    validateNumbers({
      'transform2d.x': transform2d.x,
      'transform2d.y': transform2d.y,
      'transform2d.position.x': transform2d.position?.x,
      'transform2d.position.y': transform2d.position?.y,
      'transform2d.rotation': transform2d.rotation,
      'transform2d.scaleX': transform2d.scaleX,
      'transform2d.scaleY': transform2d.scaleY,
      'transform2d.z': transform2d.z,
    });
  }
  if (transform3d) {
    validateNumbers({
      'transform3d.x': transform3d.x,
      'transform3d.y': transform3d.y,
      'transform3d.z': transform3d.z,
      'transform3d.position.x': transform3d.position?.x,
      'transform3d.position.y': transform3d.position?.y,
      'transform3d.position.z': transform3d.position?.z,
      'transform3d.scaleX': transform3d.scaleX,
      'transform3d.scaleY': transform3d.scaleY,
      'transform3d.scaleZ': transform3d.scaleZ,
    });
    if (transform3d.rotation !== undefined) {
      normalizedQuaternionValues(transform3d.rotation, 'spawnPrefab transform3d.rotation');
    }
  }
}
