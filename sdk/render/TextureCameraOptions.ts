import type { RenderTextureName } from './RenderTextureName';
import type { ViewLayerSelection } from './ViewLayerSelection';

/** The target and view settings of a texture camera. */
export interface TextureCameraOptions {
  target: RenderTextureName;
  order?: number;
  active?: boolean;
  layers?: ViewLayerSelection;
}
