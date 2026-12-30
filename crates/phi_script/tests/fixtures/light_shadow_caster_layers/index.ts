import { Color } from 'phi-engine/math';
import type { ViewLayerName } from 'phi-engine/render';
import { Component, PointLight, SpotLight, registerComponents } from 'phi-engine/scene';

function layerText(light: PointLight | SpotLight): string {
  const layers = light.shadowCasterLayers;
  return layers === 'all' ? 'all' : `[${layers.join(',')}]`;
}

function refusesUnknown(light: PointLight | SpotLight, kind: string): void {
  const before = layerText(light);
  try {
    light.shadowCasterLayers = ['fitings' as ViewLayerName];
  } catch (error) {
    if (
      error instanceof Error &&
      error.message.includes(`${kind}.shadowCasterLayers`) &&
      error.message.includes('"lamp_fittings"') &&
      layerText(light) === before
    ) {
      return;
    }
    throw error;
  }
  throw new Error(`${kind}.shadowCasterLayers accepted an unknown layer name.`);
}

class Brighten extends Component {
  override onUpdate(): void {
    const light = this.get(PointLight) ?? this.get(SpotLight);
    if (light) light.intensity += 1;
  }
}

class Relayer extends Component {
  override onStart(): void {
    const point = this.get(PointLight);
    const light = point ?? this.get(SpotLight);
    if (!light || layerText(light) !== '[lamp_fittings]') {
      throw new Error('The shadow caster layers did not reach the script.');
    }
    if (!point) {
      light.shadowCasterLayers = [];
      this.scene.spawn({
        name: 'Spawned torch',
        spotLight: {
          color: Color.White,
          intensity: 8,
          range: 6,
          innerAngle: 0.2,
          outerAngle: 0.4,
          shadowCasterLayers: ['lamp_fittings'],
        },
      });
      return;
    }
    point.shadowCasterLayers = ['default'];
    this.scene.spawn({
      name: 'Spawned lamp',
      pointLight: { color: Color.White, intensity: 8, radius: 6, shadowCasterLayers: ['lamp_fittings'] },
    });
  }
}

class WrongLayers extends Component {
  override onStart(): void {
    const point = this.get(PointLight);
    const spot = this.get(SpotLight);
    if (point) refusesUnknown(point, 'PointLight');
    else if (spot) refusesUnknown(spot, 'SpotLight');
    else throw new Error('The light did not reach the script.');
  }
}

registerComponents({ Brighten, Relayer, WrongLayers });
