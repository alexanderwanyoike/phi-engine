import { Component, type Entity } from 'phi-engine/scene';

export class RejectSibling extends Component {
  private parent: Entity | null = null;

  private updates = 0;

  override onStart(): void {
    this.parent = this.scene.spawn({
      name: 'parent',
      children: ['a', 'b', 'c', 'd'].map((name) => ({ name, transform2d: {} })),
    });
    const singular = this.scene.spawn({ transform2d: { scaleX: 0 } });
    for (const child of [...this.parent.children].slice(0, 3)) child.setParent(singular);
  }

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates === 2 && this.parent?.children.map((child) => child.name).join('') === 'abcd')
      this.transform2d.z = 1;
  }
}
