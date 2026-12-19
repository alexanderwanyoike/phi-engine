import { Color, Vector3 } from 'phi-engine/math';
import { TextureCamera2D, TextureCamera3D, ViewLayer } from 'phi-engine/render';
import type { EntityBlueprint } from 'phi-engine/scene';

const camera = new TextureCamera3D({ target: 'portal-view', layers: ['default', 'portal'] });
camera.clipPlane = { point: Vector3.Zero, normal: Vector3.Up };
// @ts-expect-error A clip plane point is a snapshot.
camera.clipPlane.point.x = 1;
// @ts-expect-error A clip plane normal is a snapshot.
camera.clipPlane.normal.z = 1;
camera.clear = Color.White;
camera.layers = 'all';
camera.target = 'map';
const layer = new ViewLayer('portal');
layer.name = 'minimap';

export const blueprint: EntityBlueprint = {
  textureCamera2d: { target: 'map', layers: ['default'], halfHeight: 20, clear: 'sky' },
  viewLayer: { name: 'minimap' },
};

export const map = new TextureCamera2D({ target: 'map' });
map.clear = Color.White;

// @ts-expect-error A misspelt target is not in phi.toml.
camera.target = 'portal-veiw';
// @ts-expect-error A misspelt layer is not in phi.toml.
camera.layers = ['poratl'];
// @ts-expect-error A view layer has a typed name.
layer.name = 'unknown';
// @ts-expect-error A clip plane needs a normal.
camera.clipPlane = { point: Vector3.Zero };
// @ts-expect-error Only a render texture can be a texture camera target.
export const wrongTarget = new TextureCamera2D({ target: 'assets/images/hero.png' });

// @ts-expect-error A 2D clear colour is a snapshot.
map.clear.r = 0;
// @ts-expect-error The 2D background is in clear.
map.clearColor = Color.White;
// @ts-expect-error A 3D clear colour is a snapshot.
camera.clear.g = 0;
