import { isProjectFilePath } from './checkImagePath';

export function checkCubeMapPath(property: string, path: unknown): string {
  if (typeof path !== 'string' || !isProjectFilePath(path) || !/\/[^/]+\.ktx2$/i.test(path)) {
    throw new RangeError(
      `${property} needs a cube path, such as assets/sky/storm-diffuse.ktx2. It got ${JSON.stringify(path)}.`,
    );
  }
  return path;
}
