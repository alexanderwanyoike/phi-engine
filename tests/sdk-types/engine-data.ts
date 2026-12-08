import { Color } from 'phi-engine/math';
import { Component, Mesh3D, PointLight, SpotLight, Sprite2D } from 'phi-engine/scene';
import type { Entity, Transform2D, Transform3D } from 'phi-engine/scene';

class LightBehavior extends Component {
  color = Color.White;

  intensity = 1;

  radius = 2;
}

export class EngineDataReader extends Component {
  readMesh(): Mesh3D | null {
    return this.get(Mesh3D);
  }

  rejectLookupWithoutNullCheck(): Mesh3D {
    // @ts-expect-error A component mesh lookup can return null.
    return this.get(Mesh3D);
  }

  rejectScriptComponent(): void {
    // @ts-expect-error Even a matching script component uses getComponent().
    this.get(LightBehavior);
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

export function rejectScriptComponentLookup(entity: Entity): void {
  // @ts-expect-error Script components use getComponent().
  entity.get(EngineDataReader);
  // @ts-expect-error The shape of engine data does not make a script component engine data.
  entity.get(LightBehavior);
}

export function rejectLookupWithoutNullCheck(entity: Entity): Mesh3D {
  // @ts-expect-error A mesh lookup can return null.
  return entity.get(Mesh3D);
}

type Expect<T extends true> = T;
export type EngineShortcutsAreGone = Expect<
  Extract<
    'sprite2d' | 'mesh3d' | 'pointLight' | 'spotLight',
    keyof Entity | keyof Component
  > extends never
    ? true
    : false
>;
