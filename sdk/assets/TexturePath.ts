import type { ImagePath } from './ImagePath';
import type { ModelPath } from './ModelPath';

/** A material image file or an image label in a model. */
export type TexturePath = [ImagePath, `${ModelPath}#Texture${number}`][number];
