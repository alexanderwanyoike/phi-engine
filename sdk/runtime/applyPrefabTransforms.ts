import type { Entity } from '../scene/Entity';
import { applyTransform2DValues } from '../scene/Transform2D';
import { applyTransform3DValues } from '../scene/Transform3D';
import type { WireTransform2D, WireTransform3D, WireTransforms } from './WireTransforms';
import type { ValidatedPrefabTransforms } from './validatePrefabTransforms';

const identity2d: WireTransform2D = { x: 0, y: 0, rotation: 0, scale_x: 1, scale_y: 1, z: 0 };

const identity3d: WireTransform3D = {
  x: 0,
  y: 0,
  z: 0,
  rotation: [0, 0, 0, 1],
  scale_x: 1,
  scale_y: 1,
  scale_z: 1,
};

/**
 * Gives a prefab root the transforms that only its placement has. The class of its body and its
 * joint depends on them, so the root needs them before it gets its data.
 */
export function withPlacedTransforms<N extends WireTransforms>(
  root: N,
  { transform2d, transform3d }: ValidatedPrefabTransforms,
): N {
  return {
    ...root,
    transform2d: root.transform2d ?? (transform2d && identity2d),
    transform3d: root.transform3d ?? (transform3d && identity3d),
  };
}

export function applyPrefabTransforms(
  root: Entity,
  { transform2d, transform3d }: ValidatedPrefabTransforms,
): void {
  if (transform2d) applyTransform2DValues(root.transform2d, transform2d);
  if (transform3d) applyTransform3DValues(root.transform3d, transform3d);
}
