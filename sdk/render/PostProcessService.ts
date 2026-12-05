import type { EngineOutputBus } from '../runtime/EngineOutputBus';

export type Tonemap = 'aces' | 'pbr_neutral' | 'tony_mc_mapface';

export interface PostProcessPatch {
  bloomIntensity?: number;
  saturation?: number;
  exposure?: number;
  tonemap?: Tonemap;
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
