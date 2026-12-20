import { checkCubeMapPath } from '../assets/checkCubeMapPath';
import { isRecord } from '../runtime/isRecord';
import { unknownOption } from '../runtime/unknownOption';
import type { SkyLightFile } from './SkyLightFile';

const NAME = 'Environment.set skyLightFile';
const FIELDS: readonly (keyof SkyLightFile)[] = ['diffuse', 'specular'];

/** Checks the sky light file of `Environment.set` before Phi sends it. */
export function checkSkyLightFile(file: unknown): void {
  if (file === null) return;
  if (!isRecord(file)) {
    throw new RangeError(
      `${NAME} needs { diffuse, specular } or null, such as { diffuse: 'assets/sky/storm-diffuse.ktx2', specular: 'assets/sky/storm-specular.ktx2' }. It got ${JSON.stringify(file)}.`,
    );
  }
  const unknown = Object.keys(file).find((key) => !(FIELDS as readonly string[]).includes(key));
  if (unknown !== undefined) throw unknownOption(NAME, unknown, FIELDS, "'specular'");
  for (const name of FIELDS) {
    checkCubeMapPath(`${NAME}.${name}`, file[name]);
  }
}
