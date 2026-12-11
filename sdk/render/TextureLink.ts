import { checkImagePath } from '../assets/checkImagePath';
import type { ImagePath } from '../assets/ImagePath';
import { checkRenderTextureName } from '../runtime/ViewNames';
import type { RenderTextureName } from './RenderTextureName';

/** An image file or a render texture of this project. */
export type TextureLink = [ImagePath, { readonly renderTexture: RenderTextureName }][number];

/** @internal */
export interface RenderTextureWire {
  readonly render_texture: RenderTextureName;
}

/** @internal */
export type TextureLinkWire = [ImagePath, RenderTextureWire][number];

function nonemptyString(value: unknown): boolean {
  return typeof value === 'string' && value.length > 0;
}

/** @internal */
export function copyTextureLink(
  property: string,
  source: TextureLink,
  checkPath = checkImagePath,
): TextureLink {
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
export function wireTextureLink(source: TextureLink): TextureLinkWire {
  return typeof source === 'string' ? source : { render_texture: source.renderTexture };
}

/** @internal */
export function textureLinkFromWire(source: TextureLinkWire): TextureLink {
  return typeof source === 'string' ? source : { renderTexture: source.render_texture };
}
