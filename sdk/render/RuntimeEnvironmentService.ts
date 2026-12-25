import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import { checkRequiredOptions } from '../runtime/checkOptions';
import { checkSky } from './checkSky';
import { checkSkyLightFile } from './checkSkyLightFile';
import type { EnvironmentService } from './EnvironmentService';
import type { EnvironmentPatch } from './EnvironmentPatch';

const FIELDS: readonly (keyof EnvironmentPatch)[] = [
  'sky',
  'skyLightIntensity',
  'skyLightRotation',
  'skyTurn',
  'skyLightFile',
];

export class RuntimeEnvironmentService implements EnvironmentService {
  private bus: EngineOutputBus | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set(patch: EnvironmentPatch): void {
    checkRequiredOptions('Environment.set', patch, FIELDS, "{ sky: 'gradient' }");
    for (const name of ['skyLightIntensity', 'skyLightRotation', 'skyTurn'] as const) {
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
    if (patch.sky !== undefined) checkSky(patch.sky);
    if (patch.skyLightFile !== undefined) checkSkyLightFile(patch.skyLightFile);
    this.bus?.setEnvironment(patch);
  }
}
