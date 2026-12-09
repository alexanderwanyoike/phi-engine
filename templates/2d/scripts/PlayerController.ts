import { Audio } from 'phi-engine/audio';
import { Input, Press } from 'phi-engine/input';
import { Camera } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';

export class PlayerController extends Component {
  public speed = 8.0;

  override onStart(): void {
    this.log('PlayerController started');
  }

  override onFixedUpdate(dt: number): void {
    const move = Input.vector('move_x', 'move_y');
    this.transform2d.translate(move.x * this.speed * dt, move.y * this.speed * dt);
    if (move.lengthSquared() > 0.01) {
      this.transform2d.rotation = move.angle();
    }
  }

  override onUpdate(_dt: number): void {
    if (Input.action('action', Press.WasPressed)) {
      Audio.play('assets/sounds/shoot.wav');
    }
    Camera.set2D(this.transform2d.x * 0.5, this.transform2d.y * 0.5, 11.0);
  }
}
