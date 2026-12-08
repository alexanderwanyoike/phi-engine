import { Component, PointLight } from 'phi-engine/scene';
import { findComponent } from './findComponent';
import { PlayState } from './PlayState';

/** Holds the oil that keeps the warden safe. */
export class Lantern extends Component {
  public capacity = 100;

  public oilPerSecond = 2.6;

  public brightness = 9;

  private oil = this.capacity;

  private playState!: PlayState;

  /** The remaining oil, from 0 to 1. */
  get level(): number {
    return this.oil / this.capacity;
  }

  use(amount: number): void {
    this.oil = Math.max(0, this.oil - amount);
  }

  refill(amount: number): void {
    this.oil = Math.min(this.capacity, this.oil + amount);
  }

  override onStart(): void {
    this.playState = findComponent(this.scene, PlayState);
  }

  override onFixedUpdate(dt: number): void {
    if (this.playState.isActive) this.use(this.oilPerSecond * dt);
  }

  override onUpdate(_dt: number): void {
    const light = this.get(PointLight);
    if (light) {
      light.intensity = this.level > 0 ? this.brightness * (0.35 + 0.65 * this.level) : 0;
    }
  }
}
