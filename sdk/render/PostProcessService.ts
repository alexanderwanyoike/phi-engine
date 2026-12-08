import type { EngineOutputBus } from '../runtime/EngineOutputBus';

import type { PostProcessPatch } from './PostProcessPatch';

const fields = new Set(['bloomIntensity', 'saturation', 'exposure', 'tonemap', 'vignette']);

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
      const type = typeof vignette;
      const value =
        vignette !== null && (type === 'object' || type === 'function') ? type : String(vignette);
      throw new RangeError(
        `PostProcess.set needs a finite vignette of 0 or more, such as 0.14. It got ${value}.`,
      );
    }
    this.bus?.setPostProcess(patch);
  }
}
