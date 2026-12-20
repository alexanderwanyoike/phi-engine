import { Assets, type MaterialPath, type SkyMaterialPath } from 'phi-engine/assets';
import { Color, Vector2, Vector3 } from 'phi-engine/math';
import { Environment } from 'phi-engine/render';

export const material: MaterialPath = 'assets/materials/stone.mat';
export const sky: SkyMaterialPath = 'assets/materials/storm-sky.mat';

Environment.set({ sky: 'gradient' });
Environment.set({
  sky: {
    material: 'assets/materials/storm-sky.mat',
    params: {
      flashRate: 0.4,
      drift: new Vector2(1, 0),
      planetDirection: new Vector3(0, 1, 0),
      tint: Color.White,
      stars: 'assets/images/hero.png',
      view: { renderTexture: 'portal-view' },
    },
  },
  skyLightIntensity: 0.6,
});
Environment.set({ sky: { material: sky } });
Assets.preload([sky, material]);

// @ts-expect-error A mesh material is not a sky material.
Environment.set({ sky: { material: 'assets/materials/stone.mat' } });
// @ts-expect-error A screen material is not a sky material.
export const screenSky: SkyMaterialPath = 'assets/materials/crt.mat';
// @ts-expect-error This material is not in phi-names.d.ts.
Environment.set({ sky: { material: 'assets/materials/strom-sky.mat' } });
// @ts-expect-error The sky is 'gradient' or a sky material.
Environment.set({ sky: 'stars' });
// @ts-expect-error A param value is a number, a vector, a colour or a texture.
Environment.set({ sky: { material: sky, params: { flashRate: true } } });
