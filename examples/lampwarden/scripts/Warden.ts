import { Component, Input, Vector2 } from "../../../sdk";
import { Courtyard } from "./Courtyard";
import { findComponent } from "./findComponent";
import { Lantern } from "./Lantern";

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
  private velocity = new Vector2();

  override onStart(): void {
    this.courtyard = findComponent(this.scene, Courtyard);
    this.lantern = findComponent(this.scene, Lantern);
  }

  /** Adds a sudden change in speed. */
  push(change: Vector2): void {
    this.velocity = this.velocity.add(change);
  }

  override onFixedUpdate(dt: number): void {
    const direction = Input.vector("move_x", "move_z");
    const isMoving = direction.lengthSquared() > 0.01;
    const isSprinting = isMoving && Input.action("sprint");
    if (isSprinting) this.lantern.use(this.sprintOilPerSecond * dt);

    const speed = isSprinting ? this.sprintSpeed : this.walkSpeed;
    const change = direction.scale(speed).sub(this.velocity);
    this.velocity = this.velocity.add(change.scale(1 - Math.exp(-this.response * dt)));

    const { x, y } = this.courtyard.resolve(
      this.transform3d.x + this.velocity.x * dt,
      this.transform3d.z + this.velocity.y * dt,
      this.radius
    );
    this.transform3d.x = x;
    this.transform3d.z = y;

    if (isMoving) {
      this.transform3d.rotY = Math.atan2(direction.x, direction.y);
    }
  }
}
