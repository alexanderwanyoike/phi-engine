import { isProjectFilePath } from './checkImagePath';
import type { MeshPath } from './MeshPath';

function isIndex(text: string | undefined): boolean {
  return text !== undefined && /^(0|[1-9][0-9]*)$/.test(text) && Number(text) <= 0xffffffff;
}

export function checkMeshPath(property: string, path: unknown): MeshPath {
  if (typeof path === 'string') {
    const [file, label, extra] = path.split('#');
    const indexes = label?.match(/^Mesh([0-9]+)\/Primitive([0-9]+)$/);
    if (
      extra === undefined &&
      isProjectFilePath(file) &&
      /\/[^/]+\.(glb|gltf)$/i.test(file) &&
      isIndex(indexes?.[1]) &&
      isIndex(indexes?.[2])
    ) {
      return path as MeshPath;
    }
  }
  throw new Error(
    `${property} needs a mesh path, such as assets/models/hero.glb#Mesh0/Primitive0. It got ${JSON.stringify(path)}.`,
  );
}
