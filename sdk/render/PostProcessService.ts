import type { EngineOutputBus } from '../runtime/EngineOutputBus';

export class PostProcessService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set(patch: { bloomIntensity?: number; saturation?: number; exposure?: number }): void {
    this.bus?.setPostProcess(patch);
  }
}
