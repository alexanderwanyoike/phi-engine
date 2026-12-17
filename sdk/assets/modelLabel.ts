import { isProjectFilePath } from './checkImagePath';

/** Gives the label of a path such as `assets/models/hero.glb#Mesh0/Primitive0`, or null. */
export function modelLabel(path: string): string | null {
  const [file, label, extra] = path.split('#');
  if (label === undefined || extra !== undefined) return null;
  return isProjectFilePath(file) && /\/[^/]+\.(glb|gltf)$/i.test(file) ? label : null;
}

/** A glTF index has no leading zeros and fits in a u32. */
export function isModelIndex(text: string | undefined): boolean {
  return text !== undefined && /^(0|[1-9][0-9]*)$/.test(text) && Number(text) <= 0xffffffff;
}
