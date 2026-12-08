import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component, registerComponents } from 'phi-engine/scene';

class ShapeProbe extends Component {
  override onFixedUpdate(): void {
    const prop = this.scene.findByName('Prop');
    const cast = this.scene.findByName('Cast hit');
    const overlap = this.scene.findByName('Overlap hit');
    if (!prop || !cast || !overlap) throw new Error('Expected fixture entities.');

    const sphere = { kind: 'sphere', radius: 0.2 } as const;
    const direction = new Vector3(2, 0, 0);
    const wall = Physics.castShape(sphere, Vector3.Zero, direction, 10, {
      exclude: [prop],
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
    const masked = Physics.intersectShape(box, new Vector3(2.5, 0, 0), {
      mask: ['world'], exclude: [prop],
    });
    if (hits.map((entity) => entity.name).join(',') !== 'Prop,Wall' ||
        withSensor.map((entity) => entity.name).join(',') !== 'Sensor,Prop,Wall' ||
        masked.map((entity) => entity.name).join(',') !== 'Wall') {
      throw new Error('Expected sorted shape overlaps and filters.');
    }
    overlap.transform3d.position = new Vector3(hits.length, withSensor.length, masked.length);
  }
}

registerComponents({ ShapeProbe });
