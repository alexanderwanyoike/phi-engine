import { Component } from 'phi-engine/scene';

let updates = 0;
let destroyed = 0;

class Watched extends Component {
  override onUpdate(): void {
    updates += 1;
  }

  override onDestroy(): void {
    destroyed += 1;
  }
}

/** Spawns a watched entity, then reports its tag count, destroy count and update count. */
export class WatchSpawned extends Component {
  override onStart(): void {
    this.scene.spawn({ name: 'watched', tag: 'watched', components: [{ type: Watched }] });
  }

  override onUpdate(): void {
    this.entity.transform2d.x = this.scene.findByTag('watched').length;
    this.entity.transform2d.y = destroyed;
    this.entity.transform2d.z = updates;
  }
}
