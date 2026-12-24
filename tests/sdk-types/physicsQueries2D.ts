import { Vector2, Vector3 } from 'phi-engine/math';
import { Physics2D, type RayHit2D, type ShapeHit2D } from 'phi-engine/physics';
import { Component, type Entity } from 'phi-engine/scene';

export class Queries2D extends Component {
  override onFixedUpdate(): void {
    const ray: RayHit2D | null = Physics2D.intersectRay(Vector2.Zero, Vector2.Up, 10, {
      mask: ['world'],
      exclude: [this.entity],
      includeSensors: true,
    });
    const circle = { kind: 'circle', radius: 0.2 } as const;
    const cast: ShapeHit2D | null = Physics2D.castShape(circle, Vector2.Zero, Vector2.Up, 5);
    const point: Vector2 | undefined = ray?.point ?? cast?.normal;
    const hits: Entity[] = Physics2D.intersectShape(circle, point ?? Vector2.Zero);
    this.log(String(hits.length));
    // @ts-expect-error 'ghost' is not a layer of phi-names.d.ts.
    Physics2D.intersectRay(Vector2.Zero, Vector2.Up, 10, { mask: ['ghost'] });
    // @ts-expect-error A 2D shape cannot be a sphere.
    Physics2D.castShape({ kind: 'sphere', radius: 1 }, Vector2.Zero, Vector2.Up, 5);
    // @ts-expect-error A 2D hit has no z.
    this.log(String(ray?.point.z));
    // @ts-expect-error A 2D query needs a 2D position.
    Physics2D.intersectShape(circle, Vector3.Zero);
  }
}
