import { Vector2, Vector3 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';

export class MoveChild extends Component {
  private moved = false;

  override onUpdate(): void {
    const child = this.entity.findChild('child');
    if (!child) throw new Error('The script needs the child.');
    if (!this.moved) {
      this.moved = true;
      this.transform2d.x += 4;
      this.transform3d.x += 4;
      child.setWorldPosition2d(new Vector2(1, 9));
      child.setWorldPosition3d(new Vector3(-1, 6, 15));
      return;
    }

    const local2d = child.transform2d.position.distanceTo(new Vector2(2, 2));
    const local3d = child.transform3d.position.distanceTo(new Vector3(2, 2, 3));
    const world2d = child.worldTransform2d.position.distanceTo(new Vector2(1, 9));
    const world3d = child.worldTransform3d.position.distanceTo(new Vector3(-1, 6, 15));
    if (Math.max(local2d, local3d, world2d, world3d) < 0.00001) this.transform2d.z = 1;
  }
}
