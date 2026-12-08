import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component, registerComponents, Scene } from 'phi-engine/scene';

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


class RayValidationProbe extends Component {
  override onFixedUpdate(): void {
    const witness = this.scene.findByName('Results');
    const direction = new Vector3(1, 0, 0);
    const checks = [
      () => Physics.intersectRay(new Vector3(Number.NaN, 0, 0), direction, 10),
      () => Physics.intersectRay(Vector3.Zero, Vector3.Zero, 10),
      () => Physics.intersectRay(Vector3.Zero, direction, -1),
      () => Physics.intersectRay(Vector3.Zero, direction, 10, { mask: ['ghost'] }),
      () => Physics.intersectRay(Vector3.Zero, direction, 10, { mask: null }),
      () => Physics.intersectRay(Vector3.Zero, direction, 10, { exclude: [null] }),
      () => Physics.intersectRay(Vector3.Zero, direction, 10, { includeSensors: 'yes' }),
    ];
    let rejected = 0;
    for (const check of checks) {
      try {
        check();
      } catch (error) {
        if (error instanceof Error && error.message.includes('Physics.intersectRay')) rejected += 1;
      }
    }
    const empty = Physics.intersectRay(Vector3.Zero, direction, 10, { mask: [] });
    const valid = Physics.intersectRay(Vector3.Zero, direction, 10, { mask: ['world'] });
    if (witness) witness.transform3d.position = new Vector3(rejected, empty === null ? 1 : 0, valid?.distance ?? 0);
  }
}

class RayRemovalProbe extends Component {
  override onFixedUpdate(): void {
    const prop = this.scene.findByName('Prop');
    prop?.destroy();
    const hit = Physics.intersectRay(Vector3.Zero, new Vector3(1, 0, 0), 10);
    const witness = this.scene.findByName('Fixed hit');
    if (witness && hit?.entity === prop) witness.transform3d.x = hit.distance;
  }

  override onUpdate(): void {
    const hit = Physics.intersectRay(Vector3.Zero, new Vector3(1, 0, 0), 10);
    const witness = this.scene.findByName('Update hit');
    if (witness && hit?.entity.name === 'Wall') witness.transform3d.x = hit.distance;
  }
}

class RayEndSceneProbe extends Component {
  override onUpdate(): void {
    Scene.change('scenes/main.scn');
  }

  override onDestroy(): void {
    const hit = Physics.intersectRay(new Vector3(0, 0, 3), new Vector3(1, 0, 0), 10);
    if (hit?.entity.name !== 'Scene wall') throw new Error('End scene ray must hit the new wall.');
  }
}

class RayFailedDespawnProbe extends Component {
  private failed = false;

  override onFixedUpdate(): void {
    if (!this.failed) {
      this.failed = true;
      this.scene.findByName('Prop')?.destroy();
      throw new Error('Expected failed phase.');
    }
  }

  override onUpdate(): void {
    const hit = Physics.intersectRay(Vector3.Zero, new Vector3(1, 0, 0), 10);
    const witness = this.scene.findByName('Update hit');
    if (witness && hit?.entity.name === 'Prop') witness.transform3d.x = hit.distance;
    if (witness && hit?.entity.name === 'Wall') witness.transform3d.y = hit.distance;
  }
}

registerComponents({ RayProbe, RayValidationProbe, RayRemovalProbe, RayEndSceneProbe, RayFailedDespawnProbe });
