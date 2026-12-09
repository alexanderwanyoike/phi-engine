import type { EntityBlueprintInput } from '../scene/SceneAccessor';
import { readTransform2D, type Transform2DValues } from '../scene/Transform2D';
import { readTransform3D, type Transform3DValues } from '../scene/Transform3D';

export interface PreparedBlueprint {
  blueprint: EntityBlueprintInput;
  transform2d?: Transform2DValues;
  transform3d?: Transform3DValues;
  children: PreparedBlueprint[];
}

export function prepareBlueprintTransforms(blueprint: EntityBlueprintInput): PreparedBlueprint {
  const { transform2d, transform3d, children } = blueprint;
  return {
    blueprint,
    transform2d:
      transform2d === undefined ? undefined : readTransform2D(transform2d, 'scene.spawn()'),
    transform3d:
      transform3d === undefined ? undefined : readTransform3D(transform3d, 'scene.spawn()'),
    children: children?.map(prepareBlueprintTransforms) ?? [],
  };
}
