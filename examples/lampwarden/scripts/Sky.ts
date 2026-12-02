import { PostProcess } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';
import { findComponent } from './findComponent';
import { Night, type NightPhase } from './Night';

/** Makes the picture brighter at dawn and darker when the lantern goes out. */
export class Sky extends Component {
  public nightExposure = 1;

  public dawnExposure = 2.4;

  public lostExposure = 0.35;

  /** How quickly the picture changes. */
  public response = 1.2;

  private exposure = 0;

  private night!: Night;

  override onStart(): void {
    this.night = findComponent(this.scene, Night);
  }

  override onUpdate(dt: number): void {
    const target = this.exposureFor(this.night.phase);
    this.exposure += (target - this.exposure) * (1 - Math.exp(-this.response * dt));
    PostProcess.set({ exposure: this.exposure });
  }

  private exposureFor(phase: NightPhase): number {
    switch (phase) {
      case 'play':
        return this.nightExposure;
      case 'lost':
        return this.lostExposure;
      case 'dawn':
      case 'won':
        return this.dawnExposure;
    }
  }
}
