import { Body3D, Physics } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { hipsOf } from './hipsOf';

/**
 * Resets the interpolation of the hips in each fixed step after another tool started the ragdoll,
 * and spawns `reset` after the first reset. The hips have no joint, so only the rig makes them
 * free.
 */
export class LimpReset extends Component {
  private reported = false;

  override onFixedUpdate(): void {
    const hips = hipsOf(this.entity);
    if (hips?.get(Body3D)?.kind !== 'dynamic') return;
    Physics.resetPhysicsInterpolation(hips);
    if (!this.reported) this.scene.spawn({ name: 'reset' });
    this.reported = true;
  }
}
