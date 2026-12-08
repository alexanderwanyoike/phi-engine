import { Component, Transform3D } from 'phi-engine/scene';
import { Quaternion, Vector3 } from 'phi-engine/math';

export class OverrideRotation extends Component {
  override onStart(): void {
    const rotation = Quaternion.fromAxisAngle(Vector3.Up, Math.PI / 2);
    const local = new Transform3D({ x: 11, rotation });
    const root = this.scene.spawnPrefab('prefabs/room.pfb', { transform3d: local });
    if (Math.abs(root.transform3d.rotation.y - rotation.y) < 0.00001)
      this.transform2d.z = 1;
  }
}
