import type { EngineOutputBus, HudBarDef } from './EngineOutputBus';

export class HudService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  _attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  setBars(bars: HudBarDef[], statusTitle?: string): void {
    this.bus?.setHud(bars, statusTitle);
  }
}
