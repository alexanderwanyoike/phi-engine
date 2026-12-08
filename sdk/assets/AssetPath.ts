import type { ImagePath } from './ImagePath';
import type { ModelPath } from './ModelPath';
import type { SoundPath } from './SoundPath';

export type AssetPath = [ModelPath, ImagePath, SoundPath][number];
