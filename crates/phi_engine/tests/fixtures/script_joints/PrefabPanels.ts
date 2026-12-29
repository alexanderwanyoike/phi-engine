import { Assets } from 'phi-engine/assets';
import { Joint2D, Joint3D } from 'phi-engine/physics';
import { Component, type Entity } from 'phi-engine/scene';
import { check } from './checks';

const hinge = 'prefabs/hinge.pfb';
const fixed = 'prefabs/fixed.pfb';

/** Spawns prefabs whose root has a joint and gets its transform from the placement. */
export class PrefabPanels extends Component {
  private flat: Entity | null = null;

  override onStart(): void {
    Assets.preload([hinge, fixed]);
  }

  override onFixedUpdate(): void {
    if (!Assets.isReady(hinge) || !Assets.isReady(fixed)) return;
    if (this.flat) {
      const joint = this.flat.get(Joint2D);
      if (joint) joint.enabled = false;
      return;
    }
    const frame = this.scene.findByName('Frame');
    if (!frame) throw new Error('The scene has a frame');
    this.flat = this.scene.spawnPrefab(hinge, { parent: frame, transform2d: { x: 1 } });
    check(this.flat.transform2d.x === 1, 'the root has the place of the placement');
    check(this.flat.get(Joint2D)?.limitsDegrees?.join() === '-80,10', 'the 2D hinge');
    const placed = this.scene.spawnPrefab(fixed, { parent: frame, transform2d: { x: 2 } });
    check(placed.get(Joint2D)?.kind === 'fixed', 'the 2D fixed joint');
    check(placed.get(Joint3D) === null, 'no 3D joint');
    this.scene.spawn({ name: 'Done' });
  }
}
