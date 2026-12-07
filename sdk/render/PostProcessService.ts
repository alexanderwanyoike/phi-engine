import type { EngineOutputBus } from '../runtime/EngineOutputBus';

import type { PostProcessPatch } from './PostProcessPatch';

export class PostProcessService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set(patch: PostProcessPatch): void {
    const { vignette } = patch;
    if (vignette !== undefined && (vignette < 0 || !Number.isFinite(Math.fround(vignette)))) {
      throw new RangeError(
        `PostProcess.set needs a finite vignette of 0 or more, such as 0.14. It got ${vignette}.`,
      );
    }
    this.bus?.setPostProcess(patch);
  }
}
