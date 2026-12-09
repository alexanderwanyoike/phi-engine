import type { MeshPath } from '../assets/MeshPath';
import type { MeshShape3D } from '../scene/Mesh3D';

export type MeshSourceWire = { shape: MeshShape3D } | { mesh: MeshPath };

export const MeshSource = Symbol('mesh source');
