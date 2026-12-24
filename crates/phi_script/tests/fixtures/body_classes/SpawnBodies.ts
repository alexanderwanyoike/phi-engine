import type { EntityBlueprint } from 'phi-engine/scene';
import { Component } from 'phi-engine/scene';
import { expectClass } from './expectClass';

const body = { kind: 'dynamic' } as const;

const cases: readonly [EntityBlueprint, 2 | 3, string][] = [
  [{ body, transform2d: {} }, 2, 'A spawn with a 2D transform'],
  [{ body, transform3d: {} }, 3, 'A spawn with a 3D transform'],
  [{ body, transform2d: {}, transform3d: {} }, 3, 'A spawn with both transforms'],
  [{ body, collider2d: {} }, 2, 'A spawn with a 2D collider'],
  [{ body, collider3d: {} }, 3, 'A spawn with a 3D collider'],
  [{ body, collider2d: {}, transform3d: {} }, 2, 'A spawn with a 2D collider and a 3D transform'],
];

export class SpawnBodies extends Component {
  override onStart(): void {
    for (const [blueprint, dimension, situation] of cases) {
      expectClass(this.scene.spawn(blueprint), dimension, situation);
    }
    this.transform2d.x = 1;
  }
}
