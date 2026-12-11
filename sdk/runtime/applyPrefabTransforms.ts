import type { Entity } from '../scene/Entity';
import { applyTransform2DValues } from '../scene/Transform2D';
import { applyTransform3DValues } from '../scene/Transform3D';
import type { ValidatedPrefabTransforms } from './validatePrefabTransforms';

export function applyPrefabTransforms(
  root: Entity,
  { transform2d, transform3d }: ValidatedPrefabTransforms,
): void {
  if (transform2d) applyTransform2DValues(root.transform2d, transform2d);
  if (transform3d) applyTransform3DValues(root.transform3d, transform3d);
}
