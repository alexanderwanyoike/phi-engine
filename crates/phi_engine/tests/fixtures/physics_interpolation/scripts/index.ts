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

class EligibilityProbe extends Component {
  override onStart(): void {
    const child = this.scene.findByName('Child');
    const implicit = this.scene.findByName('Implicit');
    if (!child || !implicit) throw new Error('Expected the two bodies.');
    if (Physics.interpolatedPosition(child) !== null) throw new Error('A child body has no root interpolation.');
    let rejected = false;
    try { Physics.resetPhysicsInterpolation(child); } catch (error) {
      rejected = error instanceof RangeError;
    }
    if (!rejected) throw new Error('A child reset must fail in the script call.');
    const origin = Physics.interpolatedPosition(implicit);
    if (!origin || origin.length() !== 0) throw new Error('A collider-only root starts at the origin.');
    Physics.resetPhysicsInterpolation(implicit);
    const spawned = this.scene.spawn({ name: 'Spawned', body: { kind: 'kinematic' }, collider3d: {} });
    if (Physics.interpolatedPosition(spawned)?.length() !== 0) throw new Error('A same-phase root starts at the origin.');
  }
}

class DisabledMoveProbe extends Component {
  override onUpdate(): void {
    if (Time.frame !== 2) return;
    this.transform3d.y = 9;
    const witness = this.scene.findByName('Witness');
    const position = Physics.interpolatedPosition(this.entity);
    if (witness && position) witness.transform3d.x = position.y;
  }
}

registerComponents({ InterpolationProbe, TeleportProbe, SideProbe, EligibilityProbe, DisabledMoveProbe });
