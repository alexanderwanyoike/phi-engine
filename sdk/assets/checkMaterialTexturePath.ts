import { checkImagePath } from './checkImagePath';
import { isModelIndex, modelLabel } from './modelLabel';

export function checkMaterialTexturePath(property: string, path: unknown): string {
  if (typeof path === 'string') {
    const index = modelLabel(path)?.match(/^Texture([0-9]+)$/)?.[1];
    if (isModelIndex(index)) return path;
  }
  return checkImagePath(property, path);
}
