import { Component, type Entity } from 'phi-engine/scene';

export class SpawnDetach extends Component {
  private child: Entity | null = null;

  private updates = 0;

  override onStart(): void {
    const parent = this.scene.spawn({
      name: 'parent',
      transform2d: { x: 10 },
      children: [{ name: 'child', transform2d: { x: 2 } }],
    });
    this.child = parent.findChild('child');
    this.child?.setParent(null, { keepWorldTransform: false });
  }

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates === 2 && this.child?.worldTransform2d.position.x === 2) this.transform2d.z = 1;
  }
}
