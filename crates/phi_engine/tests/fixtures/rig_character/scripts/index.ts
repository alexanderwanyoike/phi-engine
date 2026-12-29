import { Quaternion, Vector3 } from 'phi-engine/math';
import { CharacterBody3D } from 'phi-engine/physics';
import { Component, registerComponents } from 'phi-engine/scene';

function character(component: Component): CharacterBody3D {
  const body = component.get(CharacterBody3D);
  if (!body) throw new Error('Expected a 3D character.');
  return body;
}

/** Walks with a fixed speed and falls on no floor. */
class Walker extends Component {
  vx = 0;

  vz = 0;

  override onFixedUpdate(dt: number): void {
    const body = character(this);
    body.velocity.x = this.vx;
    body.velocity.z = this.vz;
    if (!body.isOnFloor()) body.velocity.y -= 24 * dt;
    body.moveAndSlide();
  }
}

/** Turns and goes up by exact parts of a unit, and stops at step 80. */
class TurningLift extends Component {
  private step = 0;

  override onFixedUpdate(): void {
    if (this.step === 80) return;
    this.step += 1;
    this.transform3d.rotation = new Quaternion(0, this.step / 256, 0, 1);
    this.transform3d.position = new Vector3(0, this.step / 64, 0);
  }
}

registerComponents({ Walker, TurningLift });
