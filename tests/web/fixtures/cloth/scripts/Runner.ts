import { Animator } from 'phi-engine/animation';
import { Quaternion } from 'phi-engine/math';
import { CharacterBody3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

const Clips = Animator.of('assets/models/cloth.glb');

/** The steps of one round. The round then starts again at the same place. */
const ROUND = 360;
/** The steps of a speed change at the start and at the end of a run. */
const RAMP = 15;
/** The steps of a run at full speed. */
const HOLD = 30;
const SPEED = 3;
const GRAVITY = 24;
const JUMP_SPEED = 6;
/** tan(80 degrees): the turn of 160 degrees is a quaternion (0, TURN, 0, 1) before its normalization. */
const TURN = 5.671281819617709;
const TURN_STEPS = 30;

/** The speed of a run that starts at `start`: up, full, then down, in exact parts of SPEED. */
function runSpeed(step: number, start: number): number {
  const time = step - start;
  if (time < 0 || time >= 2 * RAMP + HOLD) return 0;
  if (time < RAMP) return (SPEED * (time + 1)) / RAMP;
  if (time < RAMP + HOLD) return SPEED;
  return (SPEED * (2 * RAMP + HOLD - time)) / RAMP;
}

/** A turn around Y with no sine or cosine, so the browser and the desktop give the same bits. */
function yaw(part: number): Quaternion {
  const y = TURN * part;
  const length = Math.sqrt(y * y + 1);
  return new Quaternion(0, y / length, 0, 1 / length);
}

/**
 * Runs forward so the tails trail, runs back so they press on the torso, turns 160 degrees and
 * back, and jumps. Each part starts after a still time, so the tails swing and settle.
 */
export class Runner extends Component {
  private step = 0;

  /** The clip that plays: undefined before the first one. */
  private walking: boolean | undefined;

  override onStart(): void {
    this.play(false);
  }

  override onFixedUpdate(dt: number): void {
    const body = this.get(CharacterBody3D);
    if (!body) throw new Error('Runner needs a 3D character body.');
    const step = this.step % ROUND;
    this.step += 1;
    const speed = runSpeed(step, 30) - runSpeed(step, 120);
    this.play(speed !== 0);
    if (step >= 210 && step <= 210 + TURN_STEPS) {
      this.transform3d.rotation = yaw((step - 210) / TURN_STEPS);
    } else if (step >= 260 && step <= 260 + TURN_STEPS) {
      this.transform3d.rotation = yaw((260 + TURN_STEPS - step) / TURN_STEPS);
    }
    body.velocity.x = 0;
    body.velocity.z = speed;
    if (step === 300) body.velocity.y = JUMP_SPEED;
    else if (!body.isOnFloor()) body.velocity.y -= GRAVITY * dt;
    body.moveAndSlide();
  }

  private play(walking: boolean): void {
    if (walking === this.walking) return;
    this.walking = walking;
    this.entity
      .findChild('Body')
      ?.get(Clips)
      ?.play(walking ? 'walk' : 'idle', { loop: true });
  }
}
