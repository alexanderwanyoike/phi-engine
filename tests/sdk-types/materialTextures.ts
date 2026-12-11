import { Mesh3D, type EntityBlueprint } from 'phi-engine/scene';

const mesh = new Mesh3D();
mesh.baseColorTexture = 'assets/images/hero.png';
mesh.emissiveTexture = { renderTexture: 'portal-view' };
mesh.textureMapping = 'screen';
mesh.baseColorTexture = null;

export const blueprint: EntityBlueprint = {
  mesh3d: { shape: 'plane', emissiveTexture: { renderTexture: 'map' }, textureMapping: 'screen' },
};

// @ts-expect-error A misspelt render texture is not in phi.toml.
mesh.emissiveTexture = { renderTexture: 'mapp' };
// @ts-expect-error A sound path is not an image path.
mesh.baseColorTexture = 'assets/sounds/step.wav';
// @ts-expect-error Mapping has only two values.
mesh.textureMapping = 'world';
