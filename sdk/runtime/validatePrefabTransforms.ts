import type { PrefabSpawnOptions } from '../scene/PrefabSpawnOptions';
import { readTransform2D, type Transform2DValues } from '../scene/Transform2D';
import { readTransform3D, type Transform3DValues } from '../scene/Transform3D';

export interface ValidatedPrefabTransforms {
  transform2d?: Transform2DValues;
  transform3d?: Transform3DValues;
}

export function validatePrefabTransforms({
  transform2d,
  transform3d,
}: PrefabSpawnOptions): ValidatedPrefabTransforms {
  return {
    transform2d:
      transform2d === undefined ? undefined : readTransform2D(transform2d, 'spawnPrefab'),
    transform3d:
      transform3d === undefined ? undefined : readTransform3D(transform3d, 'spawnPrefab'),
  };
}
