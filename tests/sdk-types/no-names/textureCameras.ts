import { Camera, TextureCamera2D, ViewLayer } from 'phi-engine/render';
import { Mesh3D } from 'phi-engine/scene';

const mesh = new Mesh3D();
mesh.baseColorTexture = null;

// @ts-expect-error Without phi-names.d.ts, no target name is valid.
export const camera = new TextureCamera2D({ target: 'map' });
// @ts-expect-error Without phi-names.d.ts, no layer name is valid.
export const layer = new ViewLayer('default');
// @ts-expect-error Without phi-names.d.ts, no material texture name is valid.
mesh.emissiveTexture = { renderTexture: 'map' };
// @ts-expect-error Without phi-names.d.ts, no layer name is valid.
Camera.set2D(0, 0, { layers: ['default'] });
Camera.set2D(0, 0, { layers: 'all' });

// @ts-expect-error A model label still needs a model in the names file.
mesh.baseColorTexture = 'assets/models/hero.glb#Texture0';
