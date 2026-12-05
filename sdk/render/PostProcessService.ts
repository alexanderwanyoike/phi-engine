import type { EngineOutputBus } from '../runtime/EngineOutputBus';

export interface PostProcessPatch {
  bloomIntensity?: number;
  saturation?: number;
  exposure?: number;
  vignette?: number;
}

export class PostProcessService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set(patch: PostProcessPatch): void {
    this.bus?.setPostProcess(patch);
  }
}
