import { checkImagePath } from '../assets/checkImagePath';
import type { ImagePath } from '../assets/ImagePath';
import type { TexturePath } from '../assets/TexturePath';
import { checkRenderTextureName } from '../runtime/ViewNames';
import type { RenderTextureName } from './RenderTextureName';

/** An image path or a render texture of this project. Materials also accept model image labels. */
type TextureSource<K extends 'image' | 'material'> = [
  K extends 'material' ? TexturePath : ImagePath,
  { readonly renderTexture: RenderTextureName },
][number];

/** An image file or a render texture for a sprite or interface image. */
export type TextureLink = TextureSource<'image'>;

/** A material map can also use an image inside a model. */
export type MaterialTexture = TextureSource<'material'>;

/** @internal */
export interface RenderTextureWire {
  readonly render_texture: RenderTextureName;
}

/** @internal */
export type TextureLinkWire<K extends 'image' | 'material' = 'image'> = [
  K extends 'material' ? TexturePath : ImagePath,
  RenderTextureWire,
][number];

function nonemptyString(value: unknown): boolean {
  return typeof value === 'string' && value.length > 0;
}

/** @internal */
export function copyTextureLink<K extends 'image' | 'material'>(
  property: string,
  source: TextureSource<K>,
  checkPath = checkImagePath,
): TextureSource<K> {
  if (typeof source === 'string') {
    checkPath(property, source);
    return source;
  }
  if (typeof source === 'object' && source !== null && nonemptyString(source.renderTexture)) {
    checkRenderTextureName(property, source.renderTexture);
    return Object.freeze({ renderTexture: source.renderTexture });
  }
  throw new Error(
    `${property} needs an image path or a render texture name, such as { renderTexture: "map" }. It got ${JSON.stringify(source)}.`,
  );
}

/** @internal */
export function wireTextureLink<K extends 'image' | 'material'>(
  source: TextureSource<K>,
): TextureLinkWire<K> {
  return typeof source === 'string' ? source : { render_texture: source.renderTexture };
}

/** @internal */
export function textureLinkFromWire<K extends 'image' | 'material'>(
  source: TextureLinkWire<K>,
): TextureSource<K> {
  return typeof source === 'string' ? source : { renderTexture: source.render_texture };
}
