import { Image } from 'phi-engine/ui';
import type { TextureLink } from 'phi-engine/render';

export const source: TextureLink = { renderTexture: 'map' };
export const map = new Image(source, { width: 160, height: 120 });
export const icon = new Image('assets/images/hero.png', { width: 32, height: 32 });

// @ts-expect-error A misspelt render texture name is not in phi.toml.
export const wrongMap = new Image({ renderTexture: 'mapp' }, { width: 160, height: 120 });
// @ts-expect-error A misspelt image path is not in the project.
export const wrongIcon = new Image('assets/images/heroo.png', { width: 32, height: 32 });
