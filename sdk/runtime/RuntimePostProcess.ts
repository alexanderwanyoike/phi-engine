import type { PostProcessService } from '../render/PostProcessService';
import type { EngineOutputBus } from './EngineOutputBus';

export class RuntimePostProcess implements PostProcessService {
  private bus: EngineOutputBus | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set(patch: { bloomIntensity?: number; saturation?: number; exposure?: number }): void {
    this.bus?.setPostProcess(patch);
  }
}

export const runtimePostProcess = new RuntimePostProcess();
