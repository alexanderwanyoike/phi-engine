import { Joint2D, Joint3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** Writes 1 to x if the entity "Part" has a 2D joint, and to y if it has a 3D joint. */
export class JointClassReporter extends Component {
  override onUpdate(): void {
    const part = this.scene.findByName('Part');
    this.entity.transform3d.x = Number(Boolean(part?.get(Joint2D)));
    this.entity.transform3d.y = Number(Boolean(part?.get(Joint3D)));
  }
}
