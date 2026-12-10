import { Animator } from 'phi-engine/animation';
import { Component, registerComponents } from 'phi-engine/scene';

const model = 'assets/models/strip.glb';

class PlayRun extends Component {
  override onStart(): void {
    const animator = this.entity.findChild('body')?.get(Animator.of(model));
    if (!animator || animator.clip !== null) throw new Error('Expected an idle animator.');
    animator.play('Run', { loop: true });
    if (animator.clip !== 'Run' || !animator.loop || animator.time !== 0 || animator.length !== 1) {
      throw new Error('The local animator did not change at the play call.');
    }
    if (this.entity.findChild('body')?.get(Animator.of(model))?.clip !== 'Run') {
      throw new Error('A second get must see the local play.');
    }
    this.transform3d.x = 3;
  }
}

registerComponents({ PlayRun });
