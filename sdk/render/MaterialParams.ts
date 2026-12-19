import type { Color } from '../math/Color';
import type { Vector2 } from '../math/Vector2';
import type { Vector3 } from '../math/Vector3';
import type { MaterialTexture } from './MaterialTexture';

/** A value for a parameter of a material shader. */
export type MaterialParamValue =
  number | Readonly<Vector2> | Readonly<Vector3> | Readonly<Color> | MaterialTexture;

/** Values for the parameters of a material. A parameter that is not given keeps its file value. */
export type MaterialParams = Readonly<Record<string, MaterialParamValue>>;
