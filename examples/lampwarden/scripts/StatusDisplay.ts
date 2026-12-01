import { Color, Component, Hud, type HudBarDef } from "../../../sdk";
import { findComponent } from "./findComponent";
import { Lamp } from "./Lamp";
import { Lantern } from "./Lantern";

const OIL = new Color(0.86, 0.6, 0.34, 0.95);
const LOW_OIL = new Color(0.72, 0.24, 0.16, 0.95);
const LAMP = new Color(0.94, 0.8, 0.52, 0.95);

/** Shows the oil, then one block for each lamp. */
export class StatusDisplay extends Component {
  public lowOil = 0.3;

  private lantern!: Lantern;
  private lamps: Lamp[] = [];

  override onStart(): void {
    this.lantern = findComponent(this.scene, Lantern);
    this.lamps = this.scene.findAllWith(Lamp);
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
    Hud.setBars([oil, ...lamps], "Lampwarden");
  }
}
