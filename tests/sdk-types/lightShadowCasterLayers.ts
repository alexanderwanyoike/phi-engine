import { Color } from 'phi-engine/math';
import { PointLight, SpotLight, type EntityBlueprint } from 'phi-engine/scene';

const lamp = new PointLight();
lamp.shadowCasterLayers = ['default'];
lamp.shadowCasterLayers = 'all';
lamp.shadowCasterLayers = [];

export const torch = new SpotLight({
  color: Color.White,
  intensity: 8,
  range: 10,
  innerAngle: 0.3,
  outerAngle: 0.6,
  shadowCasterLayers: ['portal'],
});

export const blueprint: EntityBlueprint = {
  pointLight: { color: Color.White, intensity: 8, radius: 6, shadowCasterLayers: ['portal'] },
};

// @ts-expect-error A misspelt layer is not in phi.toml.
lamp.shadowCasterLayers = ['poratl'];
// @ts-expect-error A single name is not a list of layers.
lamp.shadowCasterLayers = 'portal';

export const wrongTorch = new SpotLight({
  color: Color.White,
  intensity: 8,
  range: 10,
  innerAngle: 0.3,
  outerAngle: 0.6,
  // @ts-expect-error A misspelt layer is not in phi.toml.
  shadowCasterLayers: ['poratl'],
});
