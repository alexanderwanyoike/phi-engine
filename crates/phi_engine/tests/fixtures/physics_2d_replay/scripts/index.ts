import { Vector2 } from 'phi-engine/math';
import { CharacterBody2D, Physics2D } from 'phi-engine/physics';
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

function character(component: Component): CharacterBody2D {
  const body = component.get(CharacterBody2D);
  if (!body) throw new Error('Expected a 2D character.');
  return body;
}

/** Walks to the left with gravity for 135 steps, so that it climbs the step and walks down from it. */
class StepWalker extends Component {
  private step = 0;

  override onFixedUpdate(dt: number): void {
    const body = character(this);
    const fall = body.isOnFloor() ? 0 : 24 * dt;
    const walk = this.step < 135 ? -2 : 0;
    this.step += 1;
    body.velocity = new Vector2(walk, body.velocity.y - fall);
    body.moveAndSlide();
  }
}

/** Floats into each wall of its box in turn, for 60 steps each. */
class FloatingTour extends Component {
  private step = 0;

  override onFixedUpdate(): void {
    const slants = [
      new Vector2(3, 1.5),
      new Vector2(-1.5, 3),
      new Vector2(-3, -1.5),
      new Vector2(1.5, -3),
    ];
    const body = character(this);
    body.velocity = slants[Math.floor(this.step / 60) % slants.length];
    this.step += 1;
    body.moveAndSlide();
  }
}

registerComponents({ SwingPlatform, LateKick, StepWalker, FloatingTour });
