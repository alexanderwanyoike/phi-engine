import { Component, Mesh3D, PointLight, SpotLight, Sprite2D } from 'phi-engine/scene';
import type { Entity, Transform2D, Transform3D } from 'phi-engine/scene';

export class EngineDataReader extends Component {
  readMesh(): Mesh3D | null {
    return this.get(Mesh3D);
  }
}

export function readEngineData(
  entity: Entity,
): [Sprite2D | null, Mesh3D | null, PointLight | null, SpotLight | null, Transform2D, Transform3D] {
  return [
    entity.get(Sprite2D),
    entity.get(Mesh3D),
    entity.get(PointLight),
    entity.get(SpotLight),
    entity.transform2d,
    entity.transform3d,
  ];
}

export function rejectOtherEngineLookups(entity: Entity): void {
  // @ts-expect-error Script components use getComponent().
  entity.get(EngineDataReader);
  // @ts-expect-error A mesh lookup can return null.
  const mesh: Mesh3D = entity.get(Mesh3D);
  // @ts-expect-error The engine data shortcut is gone.
  const sprite = entity.sprite2d;
  void mesh;
  void sprite;
}
