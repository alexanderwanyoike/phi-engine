import { Joint3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

const kinds = ['fixed', 'hinge', 'ball', 'slider'];

/**
 * Writes the joint of the entity "Hinge" to its transform: the upper limit, the number of the kind,
 * and 1 if the object is the first one that it got. It breaks a joint with the upper limit 50.
 */
export class JointWatcher extends Component {
  private first: Joint3D | null = null;

  override onUpdate(): void {
    const joint = this.scene.findByName('Hinge')?.get(Joint3D) ?? null;
    this.first ??= joint;
    const { transform3d } = this.entity;
    transform3d.x = joint?.limitsDegrees?.[1] ?? -1;
    transform3d.y = joint ? kinds.indexOf(joint.kind) : -1;
    transform3d.z = Number(joint !== null && joint === this.first);
    if (joint?.limitsDegrees?.[1] === 50) joint.enabled = false;
  }
}
