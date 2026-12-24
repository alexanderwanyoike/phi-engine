import { Vector2 } from 'phi-engine/math';
import { Physics2D, type RayOptions } from 'phi-engine/physics';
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

registerComponents({ RayProbe, WrongRayProbe });
