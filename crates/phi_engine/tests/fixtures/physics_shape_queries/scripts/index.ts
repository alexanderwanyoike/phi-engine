import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component, registerComponents } from 'phi-engine/scene';

class ShapeProbe extends Component {
  override onFixedUpdate(): void {
    const player = this.scene.findByName('Player');
    const cast = this.scene.findByName('Cast hit');
    const overlap = this.scene.findByName('Overlap hit');
    if (!player || !cast || !overlap) throw new Error('Expected fixture entities.');

    const sphere = { kind: 'sphere', radius: 0.2 } as const;
    const direction = new Vector3(2, 0, 0);
    const wall = Physics.castShape(sphere, Vector3.Zero, direction, 10, {
      exclude: [player],
    });
    if (wall?.entity.name !== 'Wall') throw new Error('The camera arm must stop at the wall.');
    const sensor = Physics.castShape(sphere, Vector3.Zero, direction, 10, {
      includeSensors: true,
    });
    const missed = Physics.castShape(sphere, Vector3.Zero, direction, 1);
    if (sensor?.entity.name !== 'Sensor' || missed !== null) throw new Error('Expected cast options.');
    cast.transform3d.position = new Vector3(wall.distance, wall.point.x, wall.normal.x);

    const box = { kind: 'box', halfExtents: new Vector3(2.1, 1, 1) } as const;
    const hits = Physics.intersectShape(box, new Vector3(2.5, 0, 0));
    const withSensor = Physics.intersectShape(box, new Vector3(2.5, 0, 0), { includeSensors: true });
    const masked = Physics.intersectShape(box, new Vector3(2.5, 0, 0), { mask: ['world'] });
    const excluded = Physics.intersectShape(box, new Vector3(2.5, 0, 0), { exclude: [player] });
    if (hits.map((entity) => entity.name).join(',') !== 'Player,Wall' ||
        withSensor.map((entity) => entity.name).join(',') !== 'Sensor,Player,Wall' ||
        masked.map((entity) => entity.name).join(',') !== 'Wall' ||
        excluded.map((entity) => entity.name).join(',') !== 'Wall') {
      throw new Error('Expected sorted shape overlaps and filters.');
    }
    overlap.transform3d.position = new Vector3(hits.length, withSensor.length, masked.length);

    this.scene.spawn({
      name: 'Phase wall',
      transform3d: { x: 3, z: 3 },
      collider3d: {},
    });
    const start = new Vector3(0, 0, 3);
    if (Physics.castShape(sphere, start, direction, 10) !== null ||
        Physics.intersectShape(sphere, new Vector3(3, 0, 3)).length !== 0) {
      throw new Error('A same-phase spawn must not affect shape queries.');
    }
  }

  override onUpdate(): void {
    const witness = this.scene.findByName('Results');
    if (!witness) throw new Error('Expected Results.');
    const direction = new Vector3(1, 0, 0);
    const sphere = { kind: 'sphere', radius: 0.2 } as const;
    const checks = [
      () => Physics.castShape({ kind: 'sphere', radius: -1 }, Vector3.Zero, direction, 10),
      () => Physics.castShape(sphere, Vector3.Zero, Vector3.Zero, 10),
      () => Physics.intersectShape(sphere, Vector3.Zero, { mask: ['ghost'] }),
      () => Physics.intersectShape(sphere, Vector3.Zero, { includeSensors: 'yes' }),
    ];
    let rejected = 0;
    for (const check of checks) {
      try {
        check();
      } catch (error) {
        if (error instanceof Error && (error.message.includes('Physics.castShape') || error.message.includes('Physics.intersectShape'))) rejected += 1;
      }
    }
    const wall = Physics.castShape(sphere, Vector3.Zero, direction, 10, { mask: ['world'] });
    if (wall?.entity.name !== 'Wall') throw new Error('The frame update must see the wall.');
    const empty = Physics.intersectShape(sphere, Vector3.Zero, { mask: [] });
    const next = Physics.castShape(sphere, new Vector3(0, 0, 3), direction, 10);
    const overlap = Physics.intersectShape(sphere, new Vector3(3, 0, 3));
    if (next?.entity.name !== 'Phase wall' || Math.abs(next.distance - 2.3) > 0.01 ||
        overlap.length !== 1 || overlap[0].name !== 'Phase wall') {
      throw new Error('The next phase must see the spawned collider.');
    }
    witness.transform3d.position = new Vector3(rejected, wall.distance, empty.length);
  }
}

/** The top of the floor is at -99.5. A cast at a flat angle goes to it from many places. */
class WideFloorProbe extends Component {
  override onFixedUpdate(): void {
    const sphere = { kind: 'sphere', radius: 0.5 } as const;
    const direction = new Vector3(24, -7, 0);
    for (let index = 0; index < 40; index += 1) {
      const way = 0.3 + index * 0.04;
      const from = new Vector3(index * 1.7 - 30, -99 + way * 0.28, 20 - index);
      const hit = Physics.castShape(sphere, from, direction, 5);
      if (hit?.entity.name !== 'Wide floor' || Math.abs(hit.distance - way) > 0.01) {
        throw new Error(`The way to the wide floor is ${way}. The cast gave ${hit?.distance}.`);
      }
    }
    const results = this.scene.findByName('Results');
    if (!results) throw new Error('Expected Results.');
    results.transform3d.x = 1;
  }
}

registerComponents({ ShapeProbe, WideFloorProbe });
