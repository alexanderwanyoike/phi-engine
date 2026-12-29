import { Physics, Physics2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import type { Entity } from 'phi-engine/scene';

import { find } from './find';

function expectError(call: () => void, expected: string): void {
  let found = 'no error';
  try {
    call();
  } catch (error) {
    found = String(error);
  }
  if (found !== `RangeError: ${expected}`) throw new Error(`It gave: ${found}`);
}

function expectNoPlace(name: string, place: unknown): void {
  if (place !== null) throw new Error(`${name} has a place: ${String(place)}`);
}

function expectOrigin(entity: Entity): void {
  const shown = Physics2D.interpolatedPosition(entity);
  if (shown?.x !== 0 || shown.y !== 0) throw new Error(`It is not at the origin: ${String(shown)}`);
}

export class WhichBodies extends Component {
  override onStart(): void {
    const needsMovingRoot = (entity: Entity) =>
      'Physics2D.resetPhysicsInterpolation needs a moving root 2D body, a 2D character below a parent ' +
      'or a dynamic 2D body on an enabled joint. ' +
      `It got entity ${entity.id}.`;
    const witness = find(this.scene, 'Witness');
    const still = this.scene.spawn({ transform2d: {}, body: {} });
    const child = this.scene.spawn({ transform2d: {}, body: { kind: 'kinematic' } });
    child.setParent(this.entity);
    for (const [name, entity] of Object.entries({ witness, still, child })) {
      expectNoPlace(name, Physics2D.interpolatedPosition(entity));
      expectError(() => Physics2D.resetPhysicsInterpolation(entity), needsMovingRoot(entity));
    }

    const deep = this.scene.spawn({ transform3d: {}, body: { kind: 'dynamic' } });
    const hero = this.scene.spawn({ transform2d: {}, collider2d: {}, characterBody: {} });
    const giant = this.scene.spawn({ transform3d: {}, collider3d: {}, characterBody: {} });
    expectNoPlace('A 3D body', Physics2D.interpolatedPosition(deep));
    expectNoPlace('A 2D body in 3D', Physics.interpolatedPosition(this.entity));
    for (const solid of [deep, giant]) {
      expectError(
        () => Physics2D.resetPhysicsInterpolation(solid),
        `Physics2D.resetPhysicsInterpolation needs a 2D body. Entity ${solid.id} is a 3D entity. Use Physics.resetPhysicsInterpolation.`,
      );
    }
    for (const flat of [this.entity, hero]) {
      expectError(
        () => Physics.resetPhysicsInterpolation(flat),
        `Physics.resetPhysicsInterpolation needs a 3D body. Entity ${flat.id} is a 2D entity. Use Physics2D.resetPhysicsInterpolation.`,
      );
    }

    expectOrigin(hero);
    expectOrigin(find(this.scene, 'ColliderOnly'));
    expectOrigin(this.scene.spawn({ body: { kind: 'kinematic' }, collider2d: {} }));
    Physics2D.resetPhysicsInterpolation(find(this.scene, 'ColliderOnly'));
    witness.transform2d.z = 1;
  }
}
