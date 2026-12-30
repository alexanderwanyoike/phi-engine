import { Audio } from 'phi-engine/audio';
import { Input, Press } from 'phi-engine/input';
import { CharacterBody2D, Physics2D } from 'phi-engine/physics';
import { Camera } from 'phi-engine/render';
import { Component, Sprite2D } from 'phi-engine/scene';

export class PlayerController extends Component {
  public speed = 8.0;

  public walkFramesPerSecond = 8;

  private walkTime = 0;

  override onStart(): void {
    this.log('PlayerController started');
  }

  override onFixedUpdate(dt: number): void {
    const move = Input.vector('move_x', 'move_y');
    const body = this.get(CharacterBody2D);
    if (body) {
      body.velocity = move.scale(this.speed);
      body.moveAndSlide();
    }
    this.walkTime = move.lengthSquared() > 0.01 ? this.walkTime + dt : 0;
    const sprite = this.get(Sprite2D);
    const frame = Math.floor(this.walkTime * this.walkFramesPerSecond) % 4;
    const x = frame * 16;
    if (sprite && sprite.region?.x !== x) {
      sprite.region = { x, y: 0, width: 16, height: 24 };
    }
  }

  override onUpdate(_dt: number): void {
    if (Input.action('action', Press.WasPressed)) {
      Audio.play('assets/sounds/shoot.wav');
    }
    // Physics moves the player in fixed steps, so the camera follows the smooth shown position.
    const shown = Physics2D.interpolatedPosition(this.entity) ?? this.transform2d.position;
    Camera.set2D(shown.x * 0.5, shown.y * 0.5, { halfHeight: 11 });
  }
}
