import { Vector3 } from '../math/Vector3';
import type { Joint3DOptions, JointKind, JointLimits } from './JointOptions';
import { JointSettings, type JointSpace } from './JointSettings';
import { jointAngles, jointSwing } from './JointValidation';
import { wrongVector } from './wrongVector';
import { physicsVector3 } from './PhysicsValidation';

const fields = [
  'kind',
  'enabled',
  'anchor',
  'axis',
  'limitsDegrees',
  'limits',
  'swingDegrees',
  'twistDegrees',
];

const space: JointSpace<Vector3> = {
  className: 'Joint3D',
  origin: Vector3.Zero,
  axisExamples: { hinge: 'new Vector3(0, 0, 1)', slider: 'new Vector3(1, 0, 0)' },
  ballAxis: Vector3.Up,
  copyVector(value, field) {
    if (!(value instanceof Vector3)) throw wrongVector(value, field, 'new Vector3(0.5, 0, 0)');
    physicsVector3(value, field, 'finite');
    return Object.freeze(value.clone());
  },
};

/** Joins a 3D body to the nearest body above it. The angles are in degrees. */
export class Joint3D extends JointSettings<JointKind, Vector3> {
  declare private readonly engineDataBrand: void;

  constructor(init: Joint3DOptions) {
    super(space, init, fields);
  }

  /** The angle that a ball can swing away from its axis, or `null` for no limit. */
  get swingDegrees(): number | null {
    return this.read('swingDegrees');
  }

  set swingDegrees(value: number | null) {
    this.write('swingDegrees', value, jointSwing);
  }

  /** The angles that a ball can twist around its axis, or `null` for no limit. */
  get twistDegrees(): JointLimits | null {
    return this.read('twistDegrees');
  }

  set twistDegrees(value: JointLimits | null) {
    this.write('twistDegrees', value, jointAngles);
  }
}
