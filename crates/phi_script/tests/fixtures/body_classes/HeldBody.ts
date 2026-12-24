import { Body2D, Body3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** Puts the damping of the first 3D body in x and the damping of the current 2D body in y. */
export class HeldBody extends Component {
  private first: Body3D | null = null;

  override onUpdate(): void {
    const subject = this.scene.findByName('Subject');
    this.first ??= subject?.get(Body3D) ?? null;
    this.transform2d.x = this.first?.linearDamping ?? -1;
    this.transform2d.y = subject?.get(Body2D)?.linearDamping ?? -1;
  }
}
