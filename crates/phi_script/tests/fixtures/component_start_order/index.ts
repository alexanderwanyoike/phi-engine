import { Component, registerComponents } from 'phi-engine/scene';

class StartsBeforeUpdate extends Component {
  private started = false;

  override onStart(): void {
    if (this.started) throw new Error('A component started twice.');
    this.started = true;
    this.transform2d.x += 1;
  }

  override onFixedUpdate(): void {
    if (!this.started) throw new Error('A component updated before start.');
    this.transform2d.y += 1;
  }

  override onTriggerEnter(): void {
    if (!this.started) throw new Error('A component received a trigger before start.');
    this.transform2d.x += 10;
  }

  override onUpdate(): void {
    if (!this.started) throw new Error('A component updated before start.');
    this.transform2d.rotation += 1;
  }
}

class Spawner extends Component {
  public hook = '';
  public existing = false;
  private added = false;

  private add(): void {
    if (this.added) return;
    this.added = true;
    if (this.existing) {
      const target = this.scene.findByName('target');
      if (!target) throw new Error('The fixture has no target.');
      target.addComponent(StartsBeforeUpdate);
    } else {
      this.scene.spawn({
        name: 'target',
        ...(this.hook === 'start' ? { parent: this.entity } : {}),
        transform2d: {},
        components: [{ type: StartsBeforeUpdate }],
      });
    }
  }

  override onStart(): void {
    if (this.hook === 'start') this.add();
  }

  override onFixedUpdate(): void {
    if (this.hook === 'fixed') this.add();
    if (this.hook === 'destroy') this.entity.destroy();
  }

  override onUpdate(): void {
    if (this.hook === 'update') this.add();
  }

  override onTriggerEnter(): void {
    if (this.hook === 'trigger') this.add();
  }

  override onDestroy(): void {
    if (this.hook === 'destroy' || this.hook === 'external') this.add();
  }
}

registerComponents({ Spawner, StartsBeforeUpdate });
