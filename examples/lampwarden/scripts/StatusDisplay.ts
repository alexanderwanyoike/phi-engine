import { Color } from 'phi-engine/math';
import { Hud, type HudBarDef } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';
import { findComponent } from './findComponent';
import { Lamp } from './Lamp';
import { Lantern } from './Lantern';
import { Night } from './Night';

const OIL = new Color(0.86, 0.6, 0.34, 0.95);
const LOW_OIL = new Color(0.72, 0.24, 0.16, 0.95);
const LAMP = new Color(0.94, 0.8, 0.52, 0.95);
const NIGHT = new Color(0.6, 0.68, 0.64, 0.95);

/** Shows the oil, then one block for each lamp and each night. */
export class StatusDisplay extends Component {
  public lowOil = 0.3;

  private lantern!: Lantern;

  private lamps: Lamp[] = [];

  private night!: Night;

  override onStart(): void {
    this.lantern = findComponent(this.scene, Lantern);
    this.lamps = this.scene.findAllWith(Lamp);
    this.night = findComponent(this.scene, Night);
  }

  override onUpdate(_dt: number): void {
    const { level } = this.lantern;
    const oil: HudBarDef = {
      x: -0.94,
      y: 0.87,
      width: 0.4,
      height: 0.045,
      fill: level,
      color: level > this.lowOil ? OIL : LOW_OIL,
    };
    const lamps = this.lamps.map((lamp, index) => ({
      x: -0.94 + index * 0.083,
      y: 0.81,
      width: 0.068,
      height: 0.03,
      fill: lamp.isBurning ? 1 : 0,
      color: LAMP,
    }));
    const nights = Array.from({ length: this.night.nights }, (_, index) => ({
      x: 0.94 - (this.night.nights - index) * 0.06,
      y: 0.87,
      width: 0.045,
      height: 0.045,
      fill: index < this.night.number ? 1 : 0,
      color: NIGHT,
    }));
    Hud.setBars([oil, ...lamps, ...nights], this.message());
  }

  private message(): string {
    switch (this.night.phase) {
      case 'play': {
        const burning = this.lamps.filter((lamp) => lamp.isBurning).length;
        return `Night ${this.night.number} of ${this.night.nights}, ${burning} of ${this.lamps.length} lamps`;
      }
      case 'dawn':
        return 'Dawn';
      case 'lost':
        return 'The lantern went out. Press Space, or A on a gamepad, to try again';
      case 'won':
        return 'You kept the light. Press Space, or A on a gamepad, to play again';
    }
  }
}
