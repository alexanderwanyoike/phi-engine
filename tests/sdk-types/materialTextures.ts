import type { MaterialTexture } from 'phi-engine/render';
import { Image } from 'phi-engine/ui';
import { Mesh3D, Sprite2D, type EntityBlueprint } from 'phi-engine/scene';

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

mesh.baseColorTexture = 'assets/models/hero.glb#Texture0';
const embedded: MaterialTexture = mesh.baseColorTexture;
mesh.emissiveTexture = embedded;
const sprite = new Sprite2D();
// @ts-expect-error An embedded model image is not a sprite image file.
sprite.image = embedded;
// @ts-expect-error An embedded model image is not an interface image file.
export const wrongImage = new Image(embedded, { width: 16, height: 16 });
// @ts-expect-error The model is not in the names file.
mesh.baseColorTexture = 'assets/models/missing.glb#Texture0';
