import { Time } from 'phi-engine/game';
import { Physics2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

export class OrbitalShield extends Component {
  public targetName = 'Player';

  override onUpdate(_dt: number): void {
    const target = this.scene.findByName(this.targetName);
    if (!target) return;
    const position = Physics2D.interpolatedPosition(target) ?? target.transform2d.position;
    this.transform2d.x = position.x;
    this.transform2d.y = position.y;
    const pulse = 1.025 + 0.082 * Math.sin(Time.elapsed * 5.0);
    this.transform2d.setScale(pulse);
    this.transform2d.rotation = Time.elapsed * 1.2;
  }
}
