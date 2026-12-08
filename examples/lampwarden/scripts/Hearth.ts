import { Time } from 'phi-engine/game';
import { Component, PointLight } from 'phi-engine/scene';
import { groundDistance } from './distance';
import { findComponent } from './findComponent';
import { Lantern } from './Lantern';
import { Warden } from './Warden';

/** A fire that always burns and refills the lantern. */
export class Hearth extends Component {
  public readonly isBurning = true;

  public safeRadius = 3.6;

  public refillRadius = 2.6;

  public refillPerSecond = 30;

  public brightness = 14;

  private warden!: Warden;

  private lantern!: Lantern;

  override onStart(): void {
    this.warden = findComponent(this.scene, Warden);
    this.lantern = findComponent(this.scene, Lantern);
  }

  override onFixedUpdate(dt: number): void {
    if (groundDistance(this, this.warden) <= this.refillRadius) {
      this.lantern.refill(this.refillPerSecond * dt);
    }
  }

  override onUpdate(_dt: number): void {
    const light = this.get(PointLight);
    if (light) {
      const flicker = Math.sin(Time.elapsed * 9) * 0.05 + Math.sin(Time.elapsed * 23) * 0.03;
      light.intensity = this.brightness * (1 + flicker);
    }
  }
}
