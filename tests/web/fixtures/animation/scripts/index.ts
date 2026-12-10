import { Animator } from 'phi-engine/animation';
import { Input, Press } from 'phi-engine/input';
import { Component, registerComponents } from 'phi-engine/scene';

class PlayBend extends Component {
  #animator(name: string) {
    const animator = this.entity.findChild(name)?.get(Animator.of('assets/models/strip.glb'));
    if (!animator) throw new Error(`Model ${name} has no animator.`);
    return animator;
  }

  override onStart(): void {
    this.#animator('left').play('Bend', { time: 0.25, speed: 0, loop: true });
    this.#animator('right').play('Bend', { time: 0.75, speed: 0, loop: true });
  }

  override onFixedUpdate(): void {
    if (Input.action('animate', Press.WasPressed)) {
      for (const name of ['left', 'right']) {
        this.#animator(name).play('Bend', { speed: 1, loop: true });
      }
    }
  }
}

registerComponents({ PlayBend });
