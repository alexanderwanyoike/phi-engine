import type { EngineOutputBus } from '../runtime/EngineOutputBus';

import type { PostProcessPatch } from './PostProcessPatch';

export class PostProcessService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set(patch: PostProcessPatch): void {
    const { tonemap, vignette } = patch;
    if (
      tonemap !== undefined &&
      tonemap !== 'aces' &&
      tonemap !== 'pbr_neutral' &&
      tonemap !== 'tony_mc_mapface'
    ) {
      throw new Error(
        `PostProcess.set needs a tone map such as pbr_neutral. It got ${String(tonemap)}.`,
      );
    }
    if (
      vignette !== undefined &&
      (typeof vignette !== 'number' || vignette < 0 || !Number.isFinite(Math.fround(vignette)))
    ) {
      throw new RangeError(
        `PostProcess.set needs a finite vignette of 0 or more, such as 0.14. It got ${String(vignette)}.`,
      );
    }
    this.bus?.setPostProcess(patch);
  }
}
