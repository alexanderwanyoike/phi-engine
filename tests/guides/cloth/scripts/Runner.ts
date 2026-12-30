import { Vector3 } from 'phi-engine/math';
import { CharacterBody3D, Physics } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** Runs forward, stops so that the tails swing onto the torso, and then goes back to the start. */
export class Runner extends Component {
  speed = 2;

  private step = 0;

  // region run
  override onFixedUpdate(dt: number): void {
    this.step += 1;
    if (this.step === 120) this.respawn(new Vector3(0, 1.01, 0));
    const body = this.get(CharacterBody3D);
    if (!body) return;
    body.velocity.z = this.step < 60 ? this.speed : 0;
    if (!body.isOnFloor()) body.velocity.y -= 9.81 * dt;
    body.moveAndSlide();
  }
  // endregion run

  // region respawn
  respawn(at: Vector3): void {
    this.transform3d.position = at;
    // The cloth below the character moves with it and keeps its shape.
    Physics.resetPhysicsInterpolation(this.entity);
  }
  // endregion respawn
}
