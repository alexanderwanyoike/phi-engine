import { Input } from 'phi-engine/input';
import { Quaternion, Vector2, Vector3 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';
import { Courtyard } from './Courtyard';
import { findComponent } from './findComponent';
import { Lantern } from './Lantern';
import { PlayState } from './PlayState';

/** The character that the player controls. */
export class Warden extends Component {
  public walkSpeed = 4.4;

  public sprintSpeed = 6.8;

  /** The extra oil that sprinting uses. */
  public sprintOilPerSecond = 7;

  /** How quickly the warden reaches a new speed. */
  public response = 12;

  public radius = 0.45;

  private courtyard!: Courtyard;

  private lantern!: Lantern;

  private playState!: PlayState;

  private start = new Vector2();

  private velocity = new Vector2();

  override onStart(): void {
    this.courtyard = findComponent(this.scene, Courtyard);
    this.lantern = findComponent(this.scene, Lantern);
    this.playState = findComponent(this.scene, PlayState);
    this.start = new Vector2(this.transform3d.x, this.transform3d.z);
  }

  returnToStart(): void {
    this.transform3d.x = this.start.x;
    this.transform3d.z = this.start.y;
    this.velocity = new Vector2();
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
    const isSprinting = isMoving && Input.action('sprint');
    if (isSprinting) this.lantern.use(this.sprintOilPerSecond * dt);

    const speed = isSprinting ? this.sprintSpeed : this.walkSpeed;
    const change = direction.scale(speed).sub(this.velocity);
    this.velocity = this.velocity.add(change.scale(1 - Math.exp(-this.response * dt)));

    const { x, y } = this.courtyard.resolve(
      this.transform3d.x + this.velocity.x * dt,
      this.transform3d.z + this.velocity.y * dt,
      this.radius,
    );
    this.transform3d.x = x;
    this.transform3d.z = y;

    if (isMoving) {
      this.transform3d.rotation = Quaternion.fromAxisAngle(
        Vector3.Up,
        Math.atan2(direction.x, direction.y),
      );
    }
  }
}
