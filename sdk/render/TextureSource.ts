import type { ImagePath } from '../assets/ImagePath';
import type { TexturePath } from '../assets/TexturePath';
import type { RenderTextureName } from './RenderTextureName';

/** An image path or a render texture of this project. Materials also accept model image labels. */
export type TextureSource<K extends 'image' | 'material'> = [
  K extends 'material' ? TexturePath : ImagePath,
  { readonly renderTexture: RenderTextureName },
][number];
