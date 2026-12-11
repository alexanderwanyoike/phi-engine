import type { ImagePath } from '../assets/ImagePath';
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
export function copyTextureLink(property: string, source: TextureLink): TextureLink {
  if (typeof source === 'string' && nonemptyString(source)) {
    return source;
  }
  if (typeof source === 'object' && source !== null && nonemptyString(source.renderTexture)) {
    return { renderTexture: source.renderTexture };
  }
  throw new Error(`${property} needs an image path or a render texture name.`);
}

/** @internal */
export function wireTextureLink(source: TextureLink): TextureLinkWire {
  return typeof source === 'string' ? source : { render_texture: source.renderTexture };
}
