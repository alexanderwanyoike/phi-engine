import type { CubeMapPath } from './CubeMapPath';
import type { EffectPath } from './EffectPath';
import type { ImagePath } from './ImagePath';
import type { MaterialPath } from './MaterialPath';
import type { ModelPath } from './ModelPath';
import type { SoundPath } from './SoundPath';

export type AssetPath = [
  ModelPath,
  ImagePath,
  SoundPath,
  EffectPath,
  MaterialPath,
  CubeMapPath,
][number];
