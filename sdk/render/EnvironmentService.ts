import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { SkyLightPatch } from './SkyLightPatch';

export class EnvironmentService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set(patch: SkyLightPatch): void {
    for (const name of Object.keys(patch) as (keyof SkyLightPatch)[]) {
      const value = patch[name];
      if (
        value !== undefined &&
        (!Number.isFinite(value) || !Number.isFinite(Math.fround(value)))
      ) {
        throw new RangeError(`Environment.set ${name} needs a finite number, not ${value}.`);
      }
    }
    this.bus?.setEnvironment(patch);
  }
}
