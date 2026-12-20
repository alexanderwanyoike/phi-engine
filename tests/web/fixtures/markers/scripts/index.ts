import { Animator, type AnimatorLayer } from 'phi-engine/animation';
import { Component, registerComponents } from 'phi-engine/scene';

const block = Animator.of('assets/models/block.glb', {
  layers: { upperBody: { bones: ['Spine'] } },
});

/**
 * Walks with step markers on the base and punches with a contact marker on the upper body. Each
 * callback spawns an entity whose name is the log line, and the zero-padded number keeps the
 * order of the lines in the sorted names of the game state.
 */
class MarkerLog extends Component {
  #steps = 0;

  #lines = 0;

  #punch?: AnimatorLayer;

  override onStart(): void {
    const fighter = this.entity.findChild('fighter')?.get(block);
    if (!fighter) throw new Error('The fighter has no animator.');
    fighter.play('Walk', { loop: true });
    this.#punch = fighter.layer('upperBody');
    this.#punch.play('Aim');
    fighter.onMarker('step', (marker) => this.#log('step', marker));
    fighter.onMarker('contact', (marker) => this.#log('contact', marker));
  }

  override onFixedUpdate(): void {
    this.#steps += 1;
    if (this.#punch?.finished) this.#punch.play('Aim');
  }

  #log(callback: string, marker: object): void {
    this.#lines += 1;
    const line = String(this.#lines).padStart(3, '0');
    const entry = JSON.stringify({ callback, step: this.#steps, ...marker });
    this.scene.spawn({ name: `log ${line} ${entry}`, transform3d: {} });
  }
}

registerComponents({ MarkerLog });
