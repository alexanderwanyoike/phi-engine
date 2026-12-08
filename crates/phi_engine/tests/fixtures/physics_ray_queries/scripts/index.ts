import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component, registerComponents } from 'phi-engine/scene';

class RayProbe extends Component {
  private spawned = false;

  override onFixedUpdate(): void {
    const wall = Physics.intersectRay(Vector3.Zero, new Vector3(2, 0, 0), 10, { mask: ['world'] });
    if (wall?.entity.name !== 'Wall') throw new Error('The fixed ray must hit Wall.');
    const fixed = this.scene.findByName('Fixed hit');
    if (fixed) {
      fixed.transform3d.x = wall.distance;
      fixed.transform3d.y = wall.point.x;
      fixed.transform3d.z = wall.normal.x;
    }
    if (!this.spawned) {
      this.spawned = true;
      this.scene.spawn({
        name: 'New wall',
        transform3d: { x: 3, z: 3 },
        collider3d: {},
      });
      const early = Physics.intersectRay(new Vector3(0, 0, 3), new Vector3(1, 0, 0), 10);
      if (early !== null) throw new Error('A same-phase spawn must not be in the query yet.');
    }
  }

  override onUpdate(): void {
    const prop = Physics.intersectRay(Vector3.Zero, new Vector3(1, 0, 0), 10);
    if (prop?.entity.name !== 'Prop') throw new Error(`The update ray must hit Prop, not ${prop?.entity.name ?? 'nothing'}.`);
    const sensor = Physics.intersectRay(Vector3.Zero, new Vector3(1, 0, 0), 10, {
      includeSensors: true,
    });
    const excluded = Physics.intersectRay(Vector3.Zero, new Vector3(1, 0, 0), 10, {
      exclude: [prop.entity],
    });
    const missed = Physics.intersectRay(Vector3.Zero, new Vector3(1, 0, 0), 1);
    if (sensor?.entity.name !== 'Sensor' || excluded?.entity.name !== 'Wall' || missed !== null) {
      throw new Error('The ray must follow its sensor, exclusion and distance options.');
    }
    const update = this.scene.findByName('Update hit');
    if (update) {
      update.transform3d.x = prop.distance;
      update.transform3d.y = sensor.distance;
      update.transform3d.z = excluded.distance;
    }
    const newWall = Physics.intersectRay(new Vector3(0, 0, 3), new Vector3(1, 0, 0), 10);
    const results = this.scene.findByName('Results');
    if (results) {
      results.transform3d.x = newWall?.entity.name === 'New wall' ? newWall.distance : 0;
      results.transform3d.y = newWall?.entity.name === 'Scene wall' ? newWall.distance : 0;
    }
  }
}

registerComponents({ RayProbe });
