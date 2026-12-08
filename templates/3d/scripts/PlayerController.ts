import { Audio } from 'phi-engine/audio';
import { Input } from 'phi-engine/input';
import { Vector3 } from 'phi-engine/math';
import { Camera } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';

export class PlayerController extends Component {
  public speed = 10.0;

  public jumpForce = 9.5;

  private vy = 0;

  override onFixedUpdate(dt: number): void {
    const ix = Input.axis('move_x');
    const iz = Input.axis('move_z');
    this.transform3d.translate(ix * this.speed * dt, 0, iz * this.speed * dt);

    if (this.transform3d.y <= 0.81 && Input.actionJustPressed('jump')) {
      this.vy = this.jumpForce;
      Audio.play('assets/sounds/jump.wav');
    }
    this.vy -= 24.0 * dt;
    this.transform3d.y += this.vy * dt;
    if (this.transform3d.y < 0.8) {
      this.transform3d.y = 0.8;
      this.vy = 0;
    }
  }

  override onUpdate(_dt: number): void {
    const p = this.transform3d.position;
    Camera.set3D(new Vector3(p.x, p.y + 6.0, p.z + 10.5), new Vector3(p.x, p.y + 0.5, p.z));
  }
}
