import type { EngineOutputBus } from '../runtime/EngineOutputBus';

import type { PostProcessPatch } from './PostProcessPatch';

const fields = new Set(['bloomIntensity', 'saturation', 'exposure', 'tonemap']);

export class PostProcessService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set(patch: PostProcessPatch): void {
    if (!patch || typeof patch !== 'object' || Array.isArray(patch)) {
      throw new TypeError(
        `PostProcess.set needs an object such as { tonemap: 'pbr_neutral' }. It got ${String(patch)}.`,
      );
    }
    const unknownField = Object.keys(patch).find((field) => !fields.has(field));
    if (unknownField !== undefined) {
      throw new Error(
        `PostProcess.set does not know ${unknownField}. Use a setting such as { tonemap: 'pbr_neutral' }.`,
      );
    }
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
