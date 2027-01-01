import { Input, Press } from 'phi-engine/input';
import { Euler, Vector2, Vector3 } from 'phi-engine/math';
import { CharacterBody3D, Physics } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { findComponent } from './findComponent';
import { GRAVITY } from './gravity';
import { Lantern } from './Lantern';
import { PlayState } from './PlayState';
import { pushBodies } from './pushBodies';

/** The character that the player controls. */
export class Warden extends Component {
  public walkSpeed = 4.4;

  public sprintSpeed = 6.8;

  /** The extra oil that sprinting uses. */
  public sprintOilPerSecond = 7;

  /** How quickly the warden reaches a new speed. */
  public response = 12;

  /** The force on a barrel in the way, in newtons. */
  public pushForce = 250;

  private body!: CharacterBody3D;

  private lantern!: Lantern;

  private playState!: PlayState;

  private start = new Vector2();

  private velocity = new Vector2();

  override onStart(): void {
    const body = this.get(CharacterBody3D);
    if (!body) throw new Error('The warden needs a character body');
    this.body = body;
    this.lantern = findComponent(this.scene, Lantern);
    this.playState = findComponent(this.scene, PlayState);
    this.start = new Vector2(this.transform3d.x, this.transform3d.z);
  }

  returnToStart(): void {
    this.transform3d.x = this.start.x;
    this.transform3d.z = this.start.y;
    this.velocity = new Vector2();
    Physics.resetPhysicsInterpolation(this.entity);
  }

  /** Adds a sudden change in speed. */
  push(change: Vector2): void {
    this.velocity = this.velocity.add(change);
  }

  override onFixedUpdate(dt: number): void {
    if (!this.playState.isActive) return;

    // Forward is up the screen, which is the negative z direction.
    const input = Input.vector('move_x', 'move_forward');
    const direction = new Vector2(input.x, -input.y);
    const isMoving = direction.lengthSquared() > 0.01;
    const isSprinting = isMoving && Input.action('sprint', Press.IsDown);
    if (isSprinting) this.lantern.use(this.sprintOilPerSecond * dt);

    const speed = isSprinting ? this.sprintSpeed : this.walkSpeed;
    const change = direction.scale(speed).sub(this.velocity);
    this.velocity = this.velocity.add(change.scale(1 - Math.exp(-this.response * dt)));

    const fall = this.body.velocity.y - GRAVITY * dt;
    this.body.velocity = new Vector3(this.velocity.x, fall, this.velocity.y);
    this.body.moveAndSlide();
    const pushed = pushBodies(this.body, this.pushForce, dt);
    // A wall takes away the part of the velocity into it, so a push cannot hold the warden there.
    // A barrel takes away only the speed that it does not have.
    const { x, z } = this.body.velocity.add(pushed);
    this.velocity = new Vector2(x, z);

    if (isMoving) {
      this.transform3d.setEuler(new Euler(0, Math.atan2(direction.x, direction.y), 0));
    }
  }
}
