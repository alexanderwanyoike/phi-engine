import { checkImagePath, isProjectFilePath } from './checkImagePath';

export function checkMaterialTexturePath(property: string, path: unknown): string {
  if (typeof path === 'string') {
    const [file, label, extra] = path.split('#');
    if (
      label !== undefined &&
      extra === undefined &&
      isProjectFilePath(file) &&
      /\/[^/]+\.(glb|gltf)$/i.test(file) &&
      /^Texture(0|[1-9][0-9]*)$/.test(label) &&
      Number(label.slice(7)) <= 0xffffffff
    ) {
      return path;
    }
  }
  return checkImagePath(property, path);
}
