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
    if (this.updates !== 2) return;
    this.scene.findByName('old')?.destroy();
    const isDestroyedAtOnce = this.transform2d.x === 23 && !this.scene.findByName('new child');
    if (isDestroyedAtOnce && this.scene.findByName('survivor')?.isAlive) this.transform2d.z = 1;
  }
}
