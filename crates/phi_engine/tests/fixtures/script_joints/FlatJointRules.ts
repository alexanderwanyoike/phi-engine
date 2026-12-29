import { Vector2, Vector3 } from 'phi-engine/math';
import { Joint2D, Joint3D, type Joint2DOptions } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { check, refuses, untyped } from './checks';

/** The 2D form of `JointRules`. */
export class FlatJointRules extends Component {
  override onStart(): void {
    const entity = this.scene.findByName('Hinge');
    check(entity?.get(Joint3D) === null, 'a 2D entity has no 3D joint');
    const hinge = entity?.get(Joint2D);
    if (!hinge) throw new Error('The hinge has no joint');
    check(hinge.kind === 'hinge' && hinge.axis === null, 'the 2D hinge has no axis');
    check(hinge.anchor.distanceTo(new Vector2(-0.5, 0)) === 0, 'anchor of the 2D hinge');
    check(hinge.limitsDegrees?.join() === '-80,10', 'limits of the 2D hinge');
    refuses(() => {
      hinge.axis = new Vector2(1, 0);
    }, 'Joint2D.axis: a 2D hinge has no axis.');
    refuses(
      () => new Joint2D(untyped<Joint2DOptions>({ kind: 'ball' })),
      'Joint2D.kind: a 2D joint cannot be a ball. Use fixed, hinge or slider.',
    );
    refuses(
      () => new Joint2D(untyped<Joint2DOptions>({ kind: 'slider' })),
      'Joint2D.axis: a slider needs an axis, such as new Vector2(1, 0).',
    );
    refuses(() => {
      hinge.anchor = untyped(new Vector3(1, 0, 0));
    }, 'Joint2D.anchor needs a Vector2, such as new Vector2(0.5, 0). It got a Vector3.');
    refuses(
      () =>
        this.scene.spawn({
          transform2d: {},
          body: {},
          joint: { kind: 'slider', axis: new Vector3(1, 0, 0) },
        }),
      'Joint2D.axis needs a Vector2, such as new Vector2(0.5, 0). It got a Vector3.',
    );
    const slider = new Joint2D({ kind: 'slider', axis: new Vector2(0, 2), limits: [0, 1.5] });
    check(slider.axis?.y === 2 && slider.limits?.[1] === 1.5, 'the 2D slider');
    this.scene.spawn({ name: 'Done' });
  }
}
