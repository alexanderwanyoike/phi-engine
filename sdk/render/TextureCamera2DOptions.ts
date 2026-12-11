import type { TextureCamera2D } from './TextureCamera2D';
import type { TextureCameraOptions } from './TextureCameraOptions';

export type TextureCamera2DOptions = TextureCameraOptions &
  Partial<Pick<TextureCamera2D, 'halfHeight' | 'clearColor'>>;
