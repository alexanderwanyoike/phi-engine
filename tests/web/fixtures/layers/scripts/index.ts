import { Animator } from 'phi-engine/animation';
import { Input, Press } from 'phi-engine/input';
import { Component, registerComponents } from 'phi-engine/scene';

const block = Animator.of('assets/models/block.glb', {
  layers: { upperBody: { bones: ['Spine'] } },
});

class AimWhileWalking extends Component {
  #animator(name: string) {
    const animator = this.entity.findChild(name)?.get(block);
    if (!animator) throw new Error(`Model ${name} has no animator.`);
    return animator;
  }

  override onStart(): void {
    for (const name of ['walker', 'aimer']) {
      this.#animator(name).play('Walk', { time: 0.25, speed: 0, loop: true });
    }
    this.#animator('aimer').layer('upperBody').play('Aim', { speed: 0 });
  }

  override onFixedUpdate(): void {
    if (Input.action('animate', Press.WasPressed)) {
      for (const name of ['walker', 'aimer']) {
        this.#animator(name).play('Walk', { speed: 1, loop: true });
      }
    }
  }
}

registerComponents({ AimWhileWalking });
