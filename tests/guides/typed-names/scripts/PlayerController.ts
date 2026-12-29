import { Audio } from 'phi-engine/audio';
import { Input, Press } from 'phi-engine/input';
import { Vector3 } from 'phi-engine/math';
import { Camera } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';

export class PlayerController extends Component {
  public speed = 10.0;

  // #region sprint-speed
  public sprintSpeed = 16.0;
  // #endregion sprint-speed

  public jumpForce = 9.5;

  private vy = 0;

  private jumpUsed = false;

  override onFixedUpdate(dt: number): void {
    const ix = Input.axis('move_x');
    const iz = Input.axis('move_z');
    // #region sprint
    const speed = Input.action('sprint', Press.IsDown) ? this.sprintSpeed : this.speed;
    this.transform3d.translate(ix * speed * dt, 0, iz * speed * dt);
    // #endregion sprint

    // #region jump-buffer
    if (Input.action('jump', Press.WasPressed)) this.jumpUsed = false;

    const gravity = 24.0;
    const floorHeight = 0.8;
    this.vy -= gravity * dt;
    const nextY = this.transform3d.y + this.vy * dt;
    if (nextY > floorHeight) {
      this.transform3d.y = nextY;
    } else if (!this.jumpUsed && Input.action('jump', Press.PressedWithin(0.12))) {
      this.jumpUsed = true;
      this.vy = Math.max(0, this.jumpForce - gravity * dt);
      this.transform3d.y = floorHeight + this.vy * dt;
      Audio.play('assets/sounds/jump.wav');
    } else {
      this.transform3d.y = floorHeight;
      this.vy = 0;
    }
    // #endregion jump-buffer
  }

  override onUpdate(_dt: number): void {
    const p = this.transform3d.position;
    Camera.set3D(new Vector3(p.x, p.y + 6.0, p.z + 10.5), new Vector3(p.x, p.y + 0.5, p.z));
  }
}
