import { Vector2 } from '../math/Vector2';
import type { Joint2DOptions, JointKind } from './JointOptions';
import { JointSettings, type JointSpace } from './JointSettings';
import { wrongVector } from './wrongVector';
import { physicsVector2 } from './PhysicsValidation';

const fields = ['kind', 'enabled', 'anchor', 'axis', 'limitsDegrees', 'limits'];

const space: JointSpace<Vector2> = {
  className: 'Joint2D',
  origin: Vector2.Zero,
  axisExamples: { slider: 'new Vector2(1, 0)' },
  ballAxis: null,
  copyVector(value, field) {
    if (!(value instanceof Vector2)) throw wrongVector(value, field, 'new Vector2(0.5, 0)');
    physicsVector2(value, field, 'finite');
    return Object.freeze(value.clone());
  },
};

/** Joins a 2D body to the nearest body above it. The angles are in degrees. */
export class Joint2D extends JointSettings<Exclude<JointKind, 'ball'>, Vector2> {
  declare private readonly engineDataBrand: void;

  constructor(init: Joint2DOptions) {
    super(space, init, fields);
  }
}
