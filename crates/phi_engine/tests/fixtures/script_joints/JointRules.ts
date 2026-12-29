import { Vector2, Vector3 } from 'phi-engine/math';
import { Joint2D, Joint3D, type Joint3DOptions } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { check, refuses, untyped } from './checks';

/** Reads the joints of the scene file and tries wrong values. */
export class JointRules extends Component {
  override onStart(): void {
    this.readsTheFile();
    this.refusesAFieldOfAnotherKind();
    this.refusesAWrongValue();
    this.refusesWrongOptions();
    this.scene.spawn({ name: 'Done' });
  }

  private joint(name: string): Joint3D {
    const entity = this.scene.findByName(name);
    check(entity?.get(Joint2D) === null, `${name} has no 2D joint`);
    const joint = entity?.get(Joint3D);
    if (!joint) throw new Error(`${name} has no joint`);
    return joint;
  }

  private readsTheFile(): void {
    const hinge = this.joint('Hinge');
    check(hinge.kind === 'hinge' && !hinge.enabled, 'kind and enabled of the hinge');
    check(hinge.anchor.distanceTo(new Vector3(-0.5, 0, 0)) === 0, 'anchor of the hinge');
    check(hinge.axis?.distanceTo(new Vector3(0, 0, 1)) === 0, 'axis of the hinge');
    check(hinge.limitsDegrees?.join() === '-80,10', 'limits of the hinge');
    check(hinge.limits === null && hinge.swingDegrees === null, 'other limits of the hinge');
    check(
      [hinge.anchor, hinge.axis, hinge.limitsDegrees].every(Object.isFrozen),
      'a script can only replace the values, so each change is checked',
    );
    const ball = this.joint('Ball');
    check(ball.kind === 'ball' && ball.enabled, 'kind and enabled of the ball');
    check(ball.axis?.distanceTo(new Vector3(0, 1, 0)) === 0, 'default axis of the ball');
    check(ball.swingDegrees === 40 && ball.twistDegrees?.join() === '-20,20', 'limits of the ball');
    const slider = this.joint('Slider');
    check(slider.limits?.join() === '0,1.5' && slider.limitsDegrees === null, 'slider');
    const fixed = this.joint('Fixed');
    check(fixed.axis === null && fixed.anchor.distanceTo(new Vector3()) === 0, 'fixed joint');
  }

  private refusesAFieldOfAnotherKind(): void {
    const hinge = this.joint('Hinge');
    refuses(() => {
      hinge.swingDegrees = 20;
    }, 'Joint3D.swingDegrees: a hinge has no swing_degrees.');
    refuses(() => {
      hinge.twistDegrees = [-10, 10];
    }, 'Joint3D.twistDegrees: a hinge has no twist_degrees.');
    refuses(() => {
      hinge.limits = [0, 1];
    }, 'Joint3D.limits: a hinge has no limits.');
    refuses(() => {
      this.joint('Fixed').axis = new Vector3(0, 0, 1);
    }, 'Joint3D.axis: a fixed joint has no axis.');
    refuses(() => {
      this.joint('Slider').limitsDegrees = [0, 90];
    }, 'Joint3D.limitsDegrees: a slider has no limits_degrees.');
    check(hinge.swingDegrees === null && hinge.limits === null, 'a refused field stays null');
  }

  private refusesAWrongValue(): void {
    const hinge = this.joint('Hinge');
    const ball = this.joint('Ball');
    const angles =
      'needs two angles from -180 to 180 with the smaller angle first, such as [-80, 10].';
    for (const [value, text] of [
      [[10, -80], '[10, -80]'],
      [[-181, 0], '[-181, 0]'],
      [[0, Number.NaN], '[0, NaN]'],
      [[5], '[5]'],
      [90, '90'],
    ]) {
      refuses(() => {
        hinge.limitsDegrees = untyped(value);
      }, `Joint3D.limitsDegrees ${angles} It got ${String(text)}.`);
    }
    refuses(() => {
      ball.twistDegrees = [20, -20];
    }, `Joint3D.twistDegrees ${angles} It got [20, -20].`);
    for (const value of [0.5, 181, Number.NaN]) {
      refuses(
        () => {
          ball.swingDegrees = value;
        },
        `Joint3D.swingDegrees needs an angle from 1 to 180. For a joint that only twists, use a hinge. It got ${value}.`,
      );
    }
    refuses(() => {
      this.joint('Slider').limits = [1.5, 0];
    }, 'Joint3D.limits needs two finite distances with the smaller distance first, such as [0, 1.5]. It got [1.5, 0].');
    refuses(() => {
      hinge.axis = null;
    }, 'Joint3D.axis: a hinge needs an axis, such as new Vector3(0, 0, 1).');
    refuses(() => {
      hinge.axis = new Vector3();
    }, 'Joint3D.axis: the axis must not be zero.');
    refuses(() => {
      hinge.anchor = new Vector3(0, Number.NaN, 0);
    }, 'Joint3D.anchor.y needs a finite number, such as 0.5. It got NaN.');
    for (const [value, text] of [
      [new Vector2(1, 0), 'a Vector2'],
      [null, 'null'],
      [undefined, 'undefined'],
      [[1, 0, 0], 'an array of 3 values'],
    ]) {
      refuses(
        () => {
          hinge.anchor = untyped(value);
        },
        `Joint3D.anchor needs a Vector3, such as new Vector3(0.5, 0, 0). It got ${String(text)}.`,
      );
    }
    refuses(() => {
      hinge.enabled = untyped('yes');
    }, 'Joint3D.enabled needs true or false. It got "yes".');
    this.readsTheFile();
  }

  private refusesWrongOptions(): void {
    const axis = new Vector3(0, 0, 1);
    refuses(
      () => new Joint3D(untyped<Joint3DOptions>({ kind: 'hinge', axis, swingDegrees: 20 })),
      'Joint3D.swingDegrees: a hinge has no swing_degrees.',
    );
    refuses(
      () => new Joint3D(untyped<Joint3DOptions>({ kind: 'hinge' })),
      'Joint3D.axis: a hinge needs an axis, such as new Vector3(0, 0, 1).',
    );
    refuses(
      () => new Joint3D(untyped<Joint3DOptions>({ axis })),
      "Joint3D.kind needs 'fixed', 'hinge', 'ball' or 'slider'. It got undefined.",
    );
    refuses(
      () => this.scene.spawn({ name: 'Bad', transform3d: {}, joint: { kind: 'fixed' } }),
      "this.scene.spawn with joint needs a body, such as { body: { kind: 'dynamic' }, joint: { kind: 'fixed' } }.",
    );
    check(this.scene.findByName('Bad') === null, 'a refused spawn makes no entity');
    const vector = new Vector3(1, 0, 0);
    const joint = new Joint3D({ kind: 'slider', axis: vector });
    vector.x = 5;
    check(joint.axis?.x === 1, 'the joint keeps a copy of the axis');
  }
}
