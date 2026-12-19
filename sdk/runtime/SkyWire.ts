import type { MaterialParamValue } from '../render/MaterialParams';
import type { SkyMaterial } from '../render/SkyMaterial';
import { wireTextureLink, type TextureLinkWire } from '../render/TextureLink';

/** @internal */
export type MaterialParamWire = number | readonly number[] | TextureLinkWire<'material'>;

/** @internal */
export type SkyWire =
  'gradient' | { readonly material: string; readonly params: Record<string, MaterialParamWire> };

function wireParam(value: MaterialParamValue): MaterialParamWire {
  if (typeof value === 'number' || typeof value === 'string') return value;
  if ('renderTexture' in value) return wireTextureLink<'material'>(value);
  if ('r' in value) return [value.r, value.g, value.b, value.a];
  if ('z' in value) return [value.x, value.y, value.z];
  return [value.x, value.y];
}

/** @internal */
export function wireSky(sky: 'gradient' | SkyMaterial): SkyWire {
  if (sky === 'gradient') return sky;
  const params = Object.fromEntries(
    Object.entries(sky.params ?? {}).map(([name, value]) => [name, wireParam(value)]),
  );
  return { material: sky.material, params };
}
