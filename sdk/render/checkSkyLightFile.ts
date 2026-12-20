import { isProjectFilePath } from '../assets/checkImagePath';
import { unknownOption } from '../runtime/unknownOption';
import type { SkyLightFile } from './SkyLightFile';

const NAME = 'Environment.set skyLightFile';
const FIELDS: readonly (keyof SkyLightFile)[] = ['diffuse', 'specular'];

/** Checks the sky light file of `Environment.set` before Phi sends it. */
export function checkSkyLightFile(file: unknown): void {
  if (file === null) return;
  if (typeof file !== 'object') {
    throw new RangeError(
      `${NAME} needs { diffuse, specular } or null, such as { diffuse: 'assets/sky/storm-diffuse.ktx2', specular: 'assets/sky/storm-specular.ktx2' }. It got ${JSON.stringify(file)}.`,
    );
  }
  const unknown = Object.keys(file).find((key) => !(FIELDS as readonly string[]).includes(key));
  if (unknown !== undefined) throw unknownOption(NAME, unknown, FIELDS, "'specular'");
  for (const name of FIELDS) {
    const path: unknown = (file as Record<string, unknown>)[name];
    if (typeof path !== 'string' || !isProjectFilePath(path) || !/\.ktx2$/i.test(path)) {
      throw new RangeError(
        `${NAME}.${name} needs a cube path, such as assets/sky/storm-${name}.ktx2. It got ${String(path)}.`,
      );
    }
  }
}
