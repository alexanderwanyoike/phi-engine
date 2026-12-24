import { Vector2, Vector3 } from 'phi-engine/math';
import { Physics, Physics2D, type ColliderShape2D, type RayOptions } from 'phi-engine/physics';
import { Component, registerComponents, type Entity } from 'phi-engine/scene';

function expectEqual(what: string, actual: unknown, expected: unknown): void {
  const [got, wanted] = [JSON.stringify(actual), JSON.stringify(expected)];
  if (got !== wanted) throw new Error(`${what}: expected ${wanted}, got ${got}`);
}

/** Each probe runs its checks one time and then moves the entity `Done`. */
abstract class Probe extends Component {
  protected find(name: string): Entity {
    const entity = this.scene.findByName(name);
    if (!entity) throw new Error(`The scene has no ${name}.`);
    return entity;
  }

  protected finish(): void {
    this.find('Done').transform2d.x = 1;
  }
}

class RayProbe extends Probe {
  override onFixedUpdate(): void {
    const [player, wall] = [this.find('Player'), this.find('Wall')];
    const right = new Vector2(2, 0);
    const hit = Physics2D.intersectRay(Vector2.Zero, right, 10);
    expectEqual('ray', [hit?.entity.name, hit?.distance], ['Player', 1.5]);
    expectEqual('point', hit?.point, { x: 1.5, y: 0 });
    expectEqual('normal', hit?.normal, { x: -1, y: 0 });
    const name = (options: RayOptions): string | undefined =>
      Physics2D.intersectRay(Vector2.Zero, right, 10, options)?.entity.name;
    expectEqual('mask', name({ mask: ['world'] }), 'Wall');
    expectEqual('empty mask', name({ mask: [] }), undefined);
    expectEqual('exclude', name({ exclude: [player] }), 'Wall');
    expectEqual('exclude all', name({ exclude: [player, wall] }), undefined);
    expectEqual('sensors', name({ includeSensors: true }), 'Sensor');
    expectEqual('short ray', Physics2D.intersectRay(Vector2.Zero, right, 1), null);
    const inside = Physics2D.intersectRay(new Vector2(2, 0), right, 10);
    expectEqual('start in a collider', [inside?.entity.name, inside?.distance], ['Player', 0]);
    this.finish();
  }
}

/** Each value is wrong. The error starts with the text. */
function expectErrors(checks: readonly [() => unknown, string][]): void {
  for (const [check, expected] of checks) {
    let message = 'no error';
    try {
      check();
    } catch (error) {
      message = error instanceof Error ? error.message : String(error);
    }
    if (!message.startsWith(expected)) throw new Error(`Expected "${expected}". Got "${message}".`);
  }
}

class WrongRayProbe extends Probe {
  override onFixedUpdate(): void {
    const [zero, right] = [Vector2.Zero, new Vector2(1, 0)];
    expectErrors([
      [
        () => Physics2D.intersectRay(new Vector2(Number.NaN, 0), right, 1),
        'Physics2D.intersectRay from.x needs a finite number, such as 0.5. It got NaN.',
      ],
      [
        () => Physics2D.intersectRay(zero, zero, 1),
        'Physics2D.intersectRay needs a nonzero direction, such as (1, 0). It got (0, 0).',
      ],
      [
        () => Physics2D.intersectRay(zero, right, -1),
        'Physics2D.intersectRay maxDistance needs a finite number of 0 or more, such as 0.5. It got -1.',
      ],
      [
        () => Physics2D.intersectRay(zero, right, 1, { mask: ['ghost'] }),
        'Physics2D.intersectRay options.mask',
      ],
    ]);
    this.finish();
  }
}

function round(value: number): number {
  return Math.round(value * 100) / 100;
}

function rounded(vector?: Vector2): number[] {
  return vector ? [round(vector.x), round(vector.y)] : [];
}

class CastProbe extends Probe {
  override onFixedUpdate(): void {
    const player = this.find('Player');
    const right = new Vector2(2, 0);
    const cast = (shape: ColliderShape2D, options?: RayOptions): unknown[] => {
      const hit = Physics2D.castShape(shape, Vector2.Zero, right, 10, options);
      return hit ? [hit.entity.name, round(hit.distance)] : [];
    };
    const circle = { kind: 'circle', radius: 0.2 } as const;
    const hit = Physics2D.castShape(circle, Vector2.Zero, right, 10);
    expectEqual('point', rounded(hit?.point), [1.5, 0]);
    expectEqual('normal', rounded(hit?.normal), [-1, 0]);
    expectEqual('circle', cast(circle), ['Player', 1.3]);
    const halfExtents = new Vector2(0.25, 0.1);
    expectEqual('rectangle', cast({ kind: 'rectangle', halfExtents }), ['Player', 1.25]);
    expectEqual('capsule', cast({ kind: 'capsule', radius: 0.2, height: 1 }), ['Player', 1.3]);
    const points = [new Vector2(-0.5, -0.5), new Vector2(0.5, 0), new Vector2(-0.5, 0.5)];
    expectEqual('polygon', cast({ kind: 'polygon', points }), ['Player', 1]);
    expectEqual('mask', cast(circle, { mask: ['world'] }), ['Wall', 3.3]);
    expectEqual('exclude', cast(circle, { exclude: [player] }), ['Wall', 3.3]);
    expectEqual('sensors', cast(circle, { includeSensors: true }), ['Sensor', 0.3]);
    expectEqual('short cast', Physics2D.castShape(circle, Vector2.Zero, right, 1), null);
    this.finish();
  }
}

class WrongCastProbe extends Probe {
  override onFixedUpdate(): void {
    const [zero, right] = [Vector2.Zero, new Vector2(1, 0)];
    const circle = { kind: 'circle', radius: 0.5 } as const;
    expectErrors([
      [
        () => Physics2D.castShape({ kind: 'circle', radius: -1 }, zero, right, 1),
        'Physics2D.castShape shape.circle.radius needs a finite positive number, such as 0.5. It got -1.',
      ],
      [
        () => Physics2D.castShape(circle, zero, zero, 1),
        'Physics2D.castShape needs a nonzero direction, such as (1, 0). It got (0, 0).',
      ],
      [
        () => Physics2D.castShape(circle, zero, right, Infinity),
        'Physics2D.castShape maxDistance needs a finite number of 0 or more, such as 0.5. It got Infinity.',
      ],
    ]);
    this.finish();
  }
}

class OverlapProbe extends Probe {
  override onFixedUpdate(): void {
    const area = { kind: 'rectangle', halfExtents: new Vector2(2.1, 1) } as const;
    const names = (options?: RayOptions): string[] =>
      Physics2D.intersectShape(area, new Vector2(2.5, 0), options).map((entity) => entity.name);
    expectEqual('overlap', names(), ['Player', 'Wall']);
    expectEqual('mask', names({ mask: ['world'] }), ['Wall']);
    expectEqual('exclude', names({ exclude: [this.find('Player')] }), ['Wall']);
    expectEqual('sensors', names({ includeSensors: true }), ['Sensor', 'Player', 'Wall']);
    expectEqual('no overlap', Physics2D.intersectShape(area, new Vector2(2.5, 9)), []);
    this.finish();
  }
}

class WrongOverlapProbe extends Probe {
  override onFixedUpdate(): void {
    const line = [Vector2.Zero, new Vector2(1, 0), new Vector2(2, 0)];
    expectErrors([
      [
        () => Physics2D.intersectShape({ kind: 'polygon', points: line }, Vector2.Zero),
        'Physics2D.intersectShape shape.polygon needs a convex polygon in boundary order, such as [[0,0],[1,0],[0,1]]. It got [[0,0],[1,0],[2,0]].',
      ],
      [
        () => Physics2D.intersectShape({ kind: 'circle', radius: 1 }, new Vector2(0, Infinity)),
        'Physics2D.intersectShape position.y needs a finite number, such as 0.5. It got Infinity.',
      ],
    ]);
    this.finish();
  }
}

/** The names that a long ray and a wide shape find in each world. */
function namesInBothWorlds(): unknown[] {
  const square = { kind: 'rectangle', halfExtents: Vector2.One } as const;
  const cube = { kind: 'box', halfExtents: Vector3.One } as const;
  const names = (entities: Entity[]): string[] => entities.map((entity) => entity.name);
  return [
    Physics2D.intersectRay(Vector2.Zero, new Vector2(1, 0), 10)?.entity.name,
    names(Physics2D.intersectShape(square, new Vector2(2, 0))),
    Physics.intersectRay(Vector3.Zero, new Vector3(1, 0, 0), 10)?.entity.name,
    names(Physics.intersectShape(cube, new Vector3(2, 0, 0))),
  ];
}

const ONE_WORLD_EACH = ['Player', ['Player'], 'Solid', ['Solid']];

class BothWorldsProbe extends Probe {
  override onFixedUpdate(): void {
    expectEqual('both worlds', namesInBothWorlds(), ONE_WORLD_EACH);
    this.finish();
  }
}

class FailedPhaseProbe extends Probe {
  override onFixedUpdate(): void {
    throw new Error('Expected failed phase.');
  }

  override onUpdate(): void {
    expectEqual('after the error', namesInBothWorlds(), ONE_WORLD_EACH);
    this.finish();
  }
}

/** What each call finds at the height `y`. */
function namesAtHeight(y: number): (string | undefined)[] {
  const circle = { kind: 'circle', radius: 0.2 } as const;
  const from = new Vector2(0, y);
  return [
    Physics2D.intersectRay(from, Vector2.Right, 10)?.entity.name,
    Physics2D.castShape(circle, from, Vector2.Right, 10)?.entity.name,
    Physics2D.intersectShape(circle, new Vector2(3, y))[0]?.name,
  ];
}

class NewColliderProbe extends Probe {
  private hasSpawned = false;

  override onFixedUpdate(): void {
    if (this.hasSpawned) return;
    this.hasSpawned = true;
    this.scene.spawn({ name: 'Spawned', transform2d: { x: 3, y: 5 }, collider2d: {} });
    expectEqual('the phase of the spawn', namesAtHeight(5), [undefined, undefined, undefined]);
  }

  override onUpdate(): void {
    expectEqual('the next phase', namesAtHeight(5), ['Spawned', 'Spawned', 'Spawned']);
    if (!this.scene.findByName('Late')) return;
    expectEqual('a tool', namesAtHeight(-5), ['Late', 'Late', 'Late']);
    this.finish();
  }
}

/** The top of the floor is at -99.5. A cast at a flat angle goes to it from many places. */
class WideFloorProbe extends Probe {
  override onFixedUpdate(): void {
    const circle = { kind: 'circle', radius: 0.5 } as const;
    const direction = new Vector2(24, -7);
    for (let index = 0; index < 40; index += 1) {
      const way = 0.3 + index * 0.04;
      const from = new Vector2(index * 1.7 - 30, -99 + way * 0.28);
      const hit = Physics2D.castShape(circle, from, direction, 5);
      if (hit?.entity.name !== 'Wide floor' || Math.abs(hit.distance - way) > 0.01) {
        throw new Error(`The way to the wide floor is ${way}. The cast gave ${hit?.distance}.`);
      }
    }
    this.finish();
  }
}

registerComponents({ WideFloorProbe, RayProbe, WrongRayProbe, CastProbe, WrongCastProbe, OverlapProbe, WrongOverlapProbe, BothWorldsProbe, FailedPhaseProbe, NewColliderProbe });
