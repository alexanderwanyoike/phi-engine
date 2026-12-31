import { Component } from 'phi-engine/scene';

/** Puts the world x of "child" in z, and its parent in y: 0 for none, 1 for this entity, or 2. */
export class ObserveExternalTree extends Component {
  override onUpdate(): void {
    const child = this.scene.findByName('child');
    if (!child) return;
    this.transform2d.z = child.worldTransform2d.position.x;
    if (child.parent === null) this.transform2d.y = 0;
    else this.transform2d.y = child.parent === this.entity ? 1 : 2;
  }
}
