import { Component } from 'phi-engine/scene';
import { MarkDestroy } from './MarkDestroy';

export class DestroyStaleTree extends Component {
  private updates = 0;

  override onStart(): void {
    this.entity.name = 'counter';
    this.scene.spawn({
      name: 'old',
      transform2d: { x: 3 },
      components: [{ type: MarkDestroy }],
      children: [{
        name: 'survivor',
        transform2d: { x: 1 },
        components: [{ type: MarkDestroy }],
      }],
    });
    this.scene.spawn({
      name: 'other',
      children: [{
        name: 'new child',
        transform2d: { x: 2 },
        components: [{ type: MarkDestroy }],
      }],
    });
  }

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates === 2) this.scene.findByName('old')?.destroy();
    if (
      this.updates === 3 &&
      this.scene.findByName('survivor')?.isAlive &&
      !this.scene.findByName('new child')
    ) {
      this.transform2d.z = 1;
    }
  }
}
