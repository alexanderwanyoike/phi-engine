import { Animator, type AnimatorLayer } from 'phi-engine/animation';
import { Assets } from 'phi-engine/assets';
import { Audio } from 'phi-engine/audio';
import { Particles } from 'phi-engine/particles';
import { Component, PointLight } from 'phi-engine/scene';

const body = Animator.of('assets/models/block-character.glb', {
  layers: { upperBody: { bones: ['Spine'] } },
});
const HitSparks = Particles.of('assets/effects/hit-sparks.vfx');
const STEP_SOUND = 'assets/sounds/step.wav';

/**
 * Walks on the base layer and punches on the upper body. The markers of the prefab file time
 * the step sound and the hit sparks and flash, so a moved marker needs no script change.
 */
export class Fighter extends Component {
  public flashSeconds = 0.12;

  public flashIntensity = 8;

  public sparks = 24;

  #flashLeft = 0;

  #punch?: AnimatorLayer;

  override onStart(): void {
    Assets.preload([STEP_SOUND]);
    const animator = this.entity.findChild('Body')?.get(body);
    if (!animator) throw new Error('The fighter has no Body model.');
    animator.play('Walk', { loop: true });
    this.#punch = animator.layer('upperBody');
    this.#punch.play('Punch');
    animator.onMarker('step', (marker) => {
      // A step early in a crossfade, or on a layer at low weight, is too quiet to hear.
      if (marker.weight >= 0.5) Audio.play(STEP_SOUND);
    });
    animator.onMarker('contact', () => {
      this.entity.findChild('Fist')?.get(HitSparks)?.emitter('sparks').burst(this.sparks);
      this.#flashLeft = this.flashSeconds;
    });
  }

  override onFixedUpdate(): void {
    if (this.#punch?.finished) this.#punch.play('Punch');
  }

  override onUpdate(dt: number): void {
    this.#flashLeft = Math.max(0, this.#flashLeft - dt);
    const light = this.entity.findChild('Fist')?.get(PointLight);
    if (light) light.intensity = (this.flashIntensity * this.#flashLeft) / this.flashSeconds;
  }
}
