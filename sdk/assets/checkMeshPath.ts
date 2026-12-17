import type { MeshPath } from './MeshPath';
import { isModelIndex, modelLabel } from './modelLabel';

export function checkMeshPath(property: string, path: unknown): MeshPath {
  if (typeof path === 'string') {
    const indexes = modelLabel(path)?.match(/^Mesh([0-9]+)\/Primitive([0-9]+)$/);
    if (isModelIndex(indexes?.[1]) && isModelIndex(indexes?.[2])) return path as MeshPath;
  }
  throw new Error(
    `${property} needs a mesh path, such as assets/models/hero.glb#Mesh0/Primitive0. It got ${JSON.stringify(path)}.`,
  );
}
