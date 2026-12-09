import { Mesh3D } from 'phi-engine/scene';
import type { MeshPath } from 'phi-engine/assets';

const path: MeshPath = 'assets/models/hero.glb#Mesh0/Primitive0';

export const mesh = new Mesh3D({
  mesh: path,
  alphaMode: 'mask',
  alphaCutoff: 0.4,
  doubleSided: true,
});

mesh.mesh = path;
mesh.shape = 'cube';
mesh.alphaMode = 'blend';

// @ts-expect-error A model scene label does not name a mesh primitive.
mesh.mesh = 'assets/models/hero.glb#Scene0';
// @ts-expect-error Alpha mode names are fixed.
mesh.alphaMode = 'transparent';
// @ts-expect-error One mesh has one geometry source.
export const both = new Mesh3D({ mesh: path, shape: 'cube' });
