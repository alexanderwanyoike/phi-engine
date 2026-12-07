import type { EngineOutputBus } from '../runtime/EngineOutputBus';

import type { PostProcessPatch } from './PostProcessPatch';

export class PostProcessService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set(patch: PostProcessPatch): void {
    const { tonemap } = patch;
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
    this.bus?.setPostProcess(patch);
  }
}
