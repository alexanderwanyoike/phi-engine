import { Component } from 'phi-engine/scene';

let failed = false;

/** Destroys `target` and spawns `made`, then fails its first step. */
export class FailAfterCommands extends Component {
  override onUpdate(): void {
    if (failed) {
      const made = this.scene.findByTag('made').length;
      this.entity.transform2d.x = this.scene.findByName('target') === null ? 1 : 0;
      this.entity.transform2d.y = made;
      return;
    }
    failed = true;
    this.scene.findByName('target')?.destroy();
    this.scene.spawn({ name: 'made', tag: 'made' });
    throw new Error('fail after the commands');
  }
}
