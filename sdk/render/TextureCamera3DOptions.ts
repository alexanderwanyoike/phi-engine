import type { TextureCamera3D } from './TextureCamera3D';
import type { TextureCameraOptions } from './TextureCameraOptions';

export type TextureCamera3DOptions = TextureCameraOptions &
  Partial<Pick<TextureCamera3D, 'fovDegrees' | 'near' | 'far' | 'clear' | 'clipPlane'>>;
