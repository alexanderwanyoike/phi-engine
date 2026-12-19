import type { EffectPath } from './EffectPath';
import type { ImagePath } from './ImagePath';
import type { ModelPath } from './ModelPath';
import type { SoundPath } from './SoundPath';

export type AssetPath = [ModelPath, ImagePath, SoundPath, EffectPath][number];
