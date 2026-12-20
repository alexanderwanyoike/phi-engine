import type { AssetPath, CubeMapPath, MeshPath } from 'phi-engine/assets';

// @ts-expect-error Without phi-names.d.ts, no asset path is valid.
export const asset: AssetPath = 'assets/images/hero.png';
// @ts-expect-error Without phi-names.d.ts, no mesh path is valid.
export const mesh: MeshPath = 'assets/models/hero.glb#Mesh0/Primitive0';
// @ts-expect-error Without phi-names.d.ts, no cube path is valid.
export const cube: CubeMapPath = 'assets/sky/storm-diffuse.ktx2';
