import { checkMaterialTexturePath } from '../assets/checkMaterialTexturePath';
import { isProjectFilePath } from '../assets/checkImagePath';
import { unknownOption } from '../runtime/unknownOption';
import type { MaterialTexture } from './MaterialTexture';
import type { SkyMaterial } from './SkyMaterial';
import { copyTextureLink } from './TextureLink';

const NAME = 'Environment.set sky';

/** The keys of each vector form, in the order of its wire array. */
const VECTOR_KEYS = [
  ['r', 'g', 'b', 'a'],
  ['x', 'y', 'z'],
  ['x', 'y'],
] as const;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}

/** The shader gets each number as a 32-bit float. */
function isFiniteFloat(value: number): boolean {
  return Number.isFinite(value) && Number.isFinite(Math.fround(value));
}

function checkParam(name: string, value: unknown): void {
  const property = `${NAME}.params.${name}`;
  if (typeof value === 'string' || (isRecord(value) && 'renderTexture' in value)) {
    copyTextureLink<'material'>(property, value as MaterialTexture, checkMaterialTexturePath);
    return;
  }
  const record = isRecord(value) ? value : {};
  const numbers =
    typeof value === 'number'
      ? [value]
      : VECTOR_KEYS.find((keys) => keys.every((key) => typeof record[key] === 'number'))?.map(
          (key) => record[key] as number,
        );
  if (!numbers) {
    throw new RangeError(
      `${property} needs a number, a vector, a colour or a texture, such as 0.5. It got ${String(value)}.`,
    );
  }
  const bad = numbers.find((number) => !isFiniteFloat(number));
  if (bad !== undefined) {
    throw new RangeError(`${property} needs finite numbers. It got ${bad}.`);
  }
}

/** Checks the sky of `Environment.set` before Phi sends it. */
export function checkSky(sky: unknown): void {
  if (sky === 'gradient') return;
  if (!isRecord(sky)) {
    throw new RangeError(
      `${NAME} needs 'gradient' or { material, params }, such as 'gradient'. It got ${String(sky)}.`,
    );
  }
  const fields: readonly (keyof SkyMaterial)[] = ['material', 'params'];
  const unknown = Object.keys(sky).find((key) => !(fields as readonly string[]).includes(key));
  if (unknown !== undefined) throw unknownOption(NAME, unknown, fields, "'params'");
  const { material, params } = sky;
  if (typeof material !== 'string' || !isProjectFilePath(material) || !/\.mat$/i.test(material)) {
    throw new RangeError(
      `${NAME}.material needs a material path, such as assets/materials/space-sky.mat. It got ${String(material)}.`,
    );
  }
  if (params === undefined) return;
  if (!isRecord(params)) {
    throw new RangeError(
      `${NAME}.params needs an object of param values, such as { starDensity: 0.5 }. It got ${JSON.stringify(params)}.`,
    );
  }
  for (const [name, value] of Object.entries(params)) checkParam(name, value);
}
