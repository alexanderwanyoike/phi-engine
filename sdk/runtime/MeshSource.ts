import type { MeshShape3D } from '../scene/Mesh3D';

export type MeshSourceWire = { shape: MeshShape3D } | { mesh: string };

export const MeshSource = Symbol('mesh source');
