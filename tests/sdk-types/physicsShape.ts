import { Vector3 } from 'phi-engine/math';
import { Physics, type ShapeHit } from 'phi-engine/physics';
import { Component, type Entity } from 'phi-engine/scene';

export class CameraArm extends Component {
  override onUpdate(): void {
    const sphere = { kind: 'sphere', radius: 0.2 } as const;
    const hit: ShapeHit | null = Physics.castShape(sphere, Vector3.Zero, Vector3.Up, 5, {
      exclude: [this.entity],
      mask: ['world'],
    });
    if (hit) this.entity.name = hit.entity.name;
    const hits: Entity[] = Physics.intersectShape(sphere, Vector3.Zero);
    for (const entity of hits) {
      entity.tag = 'overlap';
    }
    // @ts-expect-error 'ghost' is not a layer of phi-names.d.ts.
    Physics.intersectShape(sphere, Vector3.Zero, { mask: ['ghost'] });
    // @ts-expect-error A 3D shape cannot be a circle.
    Physics.castShape({ kind: 'circle', radius: 1 }, Vector3.Zero, Vector3.Up, 5);
  }
}
