import type { Entity } from '../scene/Entity';
import type { PrefabSpawnOptions } from '../scene/PrefabSpawnOptions';

export function applyPrefabTransforms(
  root: Entity,
  { transform2d, transform3d }: PrefabSpawnOptions,
): void {
  if (transform2d) {
    const current = root.transform2d;
    current.x = transform2d.x ?? transform2d.position?.x ?? current.x;
    current.y = transform2d.y ?? transform2d.position?.y ?? current.y;
    current.rotation = transform2d.rotation ?? current.rotation;
    current.scaleX = transform2d.scaleX ?? current.scaleX;
    current.scaleY = transform2d.scaleY ?? current.scaleY;
    current.z = transform2d.z ?? current.z;
    root.hasTransform2d = true;
  }
  if (transform3d) {
    const current = root.transform3d;
    current.x = transform3d.x ?? transform3d.position?.x ?? current.x;
    current.y = transform3d.y ?? transform3d.position?.y ?? current.y;
    current.z = transform3d.z ?? transform3d.position?.z ?? current.z;
    if (transform3d.rotation !== undefined) current.rotation = transform3d.rotation;
    current.scaleX = transform3d.scaleX ?? current.scaleX;
    current.scaleY = transform3d.scaleY ?? current.scaleY;
    current.scaleZ = transform3d.scaleZ ?? current.scaleZ;
    root.hasTransform3d = true;
  }
}
