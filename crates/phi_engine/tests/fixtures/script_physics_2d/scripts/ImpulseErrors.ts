import { Vector2, Vector3 } from 'phi-engine/math';
import { Physics, Physics2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

function expectError(call: () => void, expected: string): void {
  let found = 'no error';
  try {
    call();
  } catch (error) {
    found = String(error);
  }
  if (found !== `RangeError: ${expected}`) throw new Error(`It gave: ${found}`);
}

export class ImpulseErrors extends Component {
  override onStart(): void {
    const body = { kind: 'dynamic' } as const;
    const flat = this.scene.spawn({ transform2d: {}, body });
    const deep = this.scene.spawn({ transform3d: {}, body });
    const still = this.scene.spawn({ transform2d: {}, body: {} });
    expectError(
      () => Physics.applyImpulse(flat, new Vector3(1, 0, 0)),
      `Physics.applyImpulse needs a 3D body. Entity ${flat.id} is a 2D entity. Use Physics2D.applyImpulse.`,
    );
    expectError(
      // JavaScript accepts the vector of the other service.
      () => Physics.applyImpulse(flat, new Vector2(1, 0) as never),
      `Physics.applyImpulse needs a 3D body. Entity ${flat.id} is a 2D entity. Use Physics2D.applyImpulse.`,
    );
    expectError(
      () => Physics2D.applyImpulse(deep, new Vector2(1, 0)),
      `Physics2D.applyImpulse needs a 2D body. Entity ${deep.id} is a 3D entity. Use Physics.applyImpulse.`,
    );
    expectError(
      () => Physics2D.applyImpulse(still, new Vector2(1, 0)),
      "Physics2D.applyImpulse needs a live 2D entity, such as a crate with Body2D.kind = 'dynamic'. " +
        `It got entity ${still.id} (body static, live true).`,
    );
    expectError(
      () => Physics2D.applyImpulse(flat, new Vector2(1, NaN)),
      'Physics2D.applyImpulse needs a finite Vector2, such as new Vector2(0, 1). It got (1, NaN).',
    );
    expectError(
      () => Physics2D.applyImpulse(flat, new Vector2(1, 0), new Vector2(NaN, 2)),
      'Physics2D.applyImpulse needs a finite point, such as hit.point. It got (NaN, 2).',
    );
    expectError(
      () => Physics.applyImpulse(deep, new Vector3(1, 0, 0), new Vector3(0, 1e39, 0)),
      'Physics.applyImpulse needs a finite point, such as hit.point. It got (0, 1e+39, 0).',
    );
    flat.destroy();
    expectError(
      () => Physics2D.applyImpulse(flat, new Vector2(1, 0)),
      "Physics2D.applyImpulse needs a live 2D entity, such as a crate with Body2D.kind = 'dynamic'. " +
        `It got entity ${flat.id} (body dynamic, live false).`,
    );
    this.transform2d.z = 1;
  }
}
