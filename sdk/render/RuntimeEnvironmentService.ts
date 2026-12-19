import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { EnvironmentService } from './EnvironmentService';
import type { EnvironmentPatch } from './EnvironmentPatch';

export class RuntimeEnvironmentService implements EnvironmentService {
  private bus: EngineOutputBus | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set(patch: EnvironmentPatch): void {
    for (const name of ['skyLightIntensity', 'skyLightRotation'] as const) {
      const value = patch[name];
      if (
        value !== undefined &&
        (!Number.isFinite(value) || !Number.isFinite(Math.fround(value)))
      ) {
        throw new RangeError(
          `Environment.set ${name} needs a finite number, such as 0.5. It got ${value}.`,
        );
      }
    }
    this.bus?.setEnvironment(patch);
  }
}
