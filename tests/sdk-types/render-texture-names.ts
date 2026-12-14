import type { RenderTextureName, ViewLayerName } from 'phi-engine/render';

export const portal: RenderTextureName = 'portal-view';
export const minimap: RenderTextureName = 'map';
export const defaultLayer: ViewLayerName = 'default';
export const portalLayer: ViewLayerName = 'portal';
// @ts-expect-error A misspelt render texture name is not in phi.toml.
export const wrongTexture: RenderTextureName = 'portal-veiw';
// @ts-expect-error A misspelt view layer name is not in phi.toml.
export const wrongLayer: ViewLayerName = 'poratl';
