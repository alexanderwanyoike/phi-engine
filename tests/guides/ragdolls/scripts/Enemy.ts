import { Animator } from 'phi-engine/animation';
import type { Vector3 } from 'phi-engine/math';
import { CharacterBody3D, Physics, PhysicsRig, type RayHit } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

// region keys
const MODEL = 'assets/models/block.glb';
const EnemyRig = PhysicsRig.of(MODEL);
const EnemyClips = Animator.of(MODEL);
// endregion keys

/** Walks forward. A hit makes it powered for a short time, and a lethal hit makes it limp. */
export class Enemy extends Component {
  speed = 1;

  private recover = 0;

  private isDead = false;

  override onStart(): void {
    this.clips()?.play('Walk', { loop: true });
  }

  // region hit
  hit(hit: RayHit, push: Vector3, lethal: boolean): void {
    const rig = this.rig();
    if (!rig) return;
    // A later hit on a dead enemy only pushes the body.
    if (lethal || this.isDead) {
      rig.startRagdoll();
      this.recover = 0; // Or the dead enemy gets up again.
      this.isDead = true;
      // The clip still moves each bone that has no part, so hold it.
      this.clips()?.play('Walk', { speed: 0 });
    } else {
      rig.startRagdoll({ strength: 0.6 });
      this.recover = 0.4;
    }
    Physics.applyImpulse(hit.entity, push, hit.point);
  }
  // endregion hit

  // region respawn
  respawn(at: Vector3): void {
    // A started rig stays where it is when the character teleports.
    this.rig()?.stopRagdoll({ blend: 0 });
    this.transform3d.position = at;
    Physics.resetPhysicsInterpolation(this.entity);
    this.isDead = false;
    this.clips()?.play('Walk', { loop: true });
  }
  // endregion respawn

  // region move
  override onFixedUpdate(dt: number): void {
    if (this.recover > 0) {
      this.recover -= dt;
      if (this.recover <= 0) this.rig()?.stopRagdoll({ blend: 0.3 });
    }
    const body = this.get(CharacterBody3D);
    if (!body) return;
    body.velocity.z = this.isDead ? 0 : this.speed;
    if (!body.isOnFloor()) body.velocity.y -= 9.81 * dt;
    body.moveAndSlide();
  }
  // endregion move

  private rig() {
    return this.entity.findChild('Body')?.get(EnemyRig) ?? null;
  }

  private clips() {
    return this.entity.findChild('Body')?.get(EnemyClips) ?? null;
  }
}
