import { Component } from "../../../sdk";

/** Holds the oil that keeps the warden safe. */
export class Lantern extends Component {
  public capacity = 100;
  public oilPerSecond = 3.5;
  public brightness = 9;

  private oil = this.capacity;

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

  override onFixedUpdate(dt: number): void {
    this.use(this.oilPerSecond * dt);
  }

  override onUpdate(_dt: number): void {
    if (this.pointLight) {
      this.pointLight.intensity = this.level > 0 ? this.brightness * (0.35 + 0.65 * this.level) : 0;
    }
  }
}
