import { Time } from 'phi-engine/game';
import { Physics } from 'phi-engine/physics';
import { Component, registerComponents } from 'phi-engine/scene';

class InterpolationProbe extends Component {
  override onUpdate(): void {
    const witness = this.scene.findByName('Witness');
    const interpolated = Physics.interpolatedPosition(this.entity);
    if (witness && interpolated) {
      witness.transform3d.x = interpolated.y;
      witness.transform3d.y = this.transform3d.y;
      witness.transform3d.z = Time.fixedFraction;
    }
  }
}

class TeleportProbe extends Component {
  override onUpdate(): void {
    if (Time.frame !== 2) return;
    this.transform3d.y = 20;
    Physics.resetPhysicsInterpolation(this.entity);
    const witness = this.scene.findByName('Witness');
    const position = Physics.interpolatedPosition(this.entity);
    if (witness && position) witness.transform3d.x = position.y;
  }
}


class SideProbe extends Component {
  override onUpdate(): void {
    const witness = this.scene.findByName('Witness');
    if (!witness) return;
    if (Physics.interpolatedPosition(witness) !== null) throw new Error('A static entity has no interpolated pose.');
    const pose = Physics.interpolatedPosition(this.entity);
    if (pose) witness.transform3d.position = pose;
  }
}

registerComponents({ InterpolationProbe, TeleportProbe, SideProbe });
