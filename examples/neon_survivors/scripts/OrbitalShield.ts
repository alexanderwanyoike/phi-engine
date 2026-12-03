import { Time } from 'phi-engine/game';
import { Component } from 'phi-engine/scene';

export class OrbitalShield extends Component {
  public targetName = 'Player';

  override onUpdate(_dt: number): void {
    const target = this.scene.findByName(this.targetName);
    if (!target) return;
    this.transform2d.x = target.transform2d.x;
    this.transform2d.y = target.transform2d.y;
    const pulse = 1.25 + 0.1 * Math.sin(Time.elapsed * 5.0);
    this.transform2d.setScale(pulse);
    this.transform2d.rotation = Time.elapsed * 1.2;
  }
}
