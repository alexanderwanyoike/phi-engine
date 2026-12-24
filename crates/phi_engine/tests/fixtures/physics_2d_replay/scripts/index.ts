import { Vector2 } from 'phi-engine/math';
import { Physics2D } from 'phi-engine/physics';
import { Component, registerComponents } from 'phi-engine/scene';

/** Moves a kinematic platform to the right and back, by exact steps of 1/32. */
class SwingPlatform extends Component {
  private step = 0;

  override onFixedUpdate(): void {
    this.step += 1;
    const phase = this.step % 160;
    const offset = (phase < 80 ? phase : 160 - phase) / 32;
    this.transform2d.position = new Vector2(12 + offset, 1);
  }
}

/** Pushes its body at step 200, when it sleeps. */
class LateKick extends Component {
  private step = 0;

  override onFixedUpdate(): void {
    this.step += 1;
    if (this.step === 200) Physics2D.applyImpulse(this.entity, new Vector2(2.5, 3));
  }
}

registerComponents({ SwingPlatform, LateKick });
