import { Assets, type CubeMapPath } from 'phi-engine/assets';
import { Environment, type SkyLightFile } from 'phi-engine/render';

Environment.set({ skyLightIntensity: 0.8, skyLightRotation: 0.5, skyTurn: 1.2 });

export const diffuse: CubeMapPath = 'assets/sky/storm-diffuse.ktx2';
const file: SkyLightFile = { diffuse, specular: 'assets/sky/storm-specular.ktx2' };
Environment.set({ skyLightFile: file });
Environment.set({ skyLightFile: null });
Assets.preload([diffuse]);

// @ts-expect-error This cube is not in phi-names.d.ts.
Environment.set({ skyLightFile: { diffuse: 'assets/sky/strom-diffuse.ktx2', specular: diffuse } });
// @ts-expect-error A sky light file needs both cubes.
Environment.set({ skyLightFile: { diffuse } });
// @ts-expect-error An image is not a cube.
export const image: CubeMapPath = 'assets/images/hero.png';

// @ts-expect-error The runtime attachment is not part of the game API.
Environment.attach = () => undefined;
