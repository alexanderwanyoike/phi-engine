import { Vector2 } from 'phi-engine/math';
import { Environment, type EnvironmentPatch } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';

const sky = 'assets/materials/storm-sky.mat';

/** Throws unless `patch` throws an error of the kind `kind` with exactly `message`. */
function expectError(patch: unknown, kind: typeof Error, message: string): void {
  try {
    Environment.set(patch as EnvironmentPatch);
  } catch (error) {
    if (!(error instanceof kind) || error.message !== message) throw error;
    return;
  }
  throw new Error(`Expected ${kind.name}: ${message}`);
}

/** Sends bad skies. Each call throws, and no call changes the environment. */
export class SkyErrors extends Component {
  override onStart(): void {
    expectError(
      { skyLightIntensity: 0.5, sky: 4 },
      RangeError,
      "Environment.set sky needs 'gradient' or { material, params }, such as 'gradient'. It got 4.",
    );
    expectError(
      { sky: 'stars' },
      RangeError,
      "Environment.set sky needs 'gradient' or { material, params }, such as 'gradient'. It got stars.",
    );
    expectError(
      { sky: { material: sky, params: { starDensity: NaN } } },
      RangeError,
      'Environment.set sky.params.starDensity needs finite numbers. It got NaN.',
    );
    expectError(
      { sky: { material: sky, params: { drift: new Vector2(Infinity, 0) } } },
      RangeError,
      'Environment.set sky.params.drift needs finite numbers. It got Infinity.',
    );
    expectError(
      { sky: { material: sky, parms: {} } },
      TypeError,
      "Environment.set sky does not know the option 'parms'. Did you mean 'params'?",
    );
    expectError(
      { sky: { material: sky, params: { flashRate: true } } },
      RangeError,
      'Environment.set sky.params.flashRate needs a number, a vector, a colour or a texture, such as 0.5. It got true.',
    );
    expectError(
      { sky: { material: sky, params: { drift: { x: 1, y: 2, z: 'a' } } } },
      RangeError,
      'Environment.set sky.params.drift needs a number, a vector, a colour or a texture, such as 0.5. It got {"x":1,"y":2,"z":"a"}.',
    );
    expectError(
      undefined,
      TypeError,
      "Environment.set needs options, such as { sky: 'gradient' }. It got undefined.",
    );
    expectError(
      { skyy: 'gradient' },
      TypeError,
      "Environment.set does not know the option 'skyy'. Did you mean 'sky'?",
    );
    expectError(
      { sky: { material: 'assets/materials/storm-sky.png' } },
      RangeError,
      'Environment.set sky.material needs a material path, such as assets/materials/space-sky.mat. It got assets/materials/storm-sky.png.',
    );
  }
}
