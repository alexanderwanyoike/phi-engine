import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { HudBarDef } from './HudBarDef';

export class HudService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  setBars(bars: HudBarDef[], statusTitle?: string): void {
    this.bus?.setHud(bars, statusTitle);
  }
}
