import { Input } from 'phi-engine/input';
import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component, Scene } from 'phi-engine/scene';

// @ts-expect-error 'jmup' is not an action of phi-names.d.ts.
Input.action('jmup');

// @ts-expect-error 'jmup' is not an action of phi-names.d.ts.
Input.actionJustPressed('jmup');

// @ts-expect-error 'jmup' is not an action of phi-names.d.ts.
Input.actionJustReleased('jmup');

// @ts-expect-error 'move_q' is not an axis of phi-names.d.ts.
Input.axis('move_q');

// @ts-expect-error 'nope' is not an axis of phi-names.d.ts.
Input.vector('move_x', 'nope');

// @ts-expect-error 'scenes/missing.scn' is not a scene of phi-names.d.ts.
Scene.change('scenes/missing.scn');

const jumping: boolean = Input.action('jump');
const dashed: boolean = Input.actionJustPressed('dash') || Input.actionJustReleased('dash');
const back: boolean = Input.actionJustPressed('ui_back');
const moveX: number = Input.axis('move_x');
const move = Input.vector('move_x', 'move_z');
Scene.change('scenes/title.scn');

export class LayerSpawner extends Component {
  override onStart(): void {
    this.scene.spawn({ collider3d: { layers: ['world'], mask: ['props'] } });
    this.scene.spawn({ collider2d: { layers: ['props'] } });
    // @ts-expect-error 'ghost' is not a collision layer of phi-names.d.ts.
    this.scene.spawn({ collider3d: { layers: ['ghost'] } });
    // @ts-expect-error 'ghost' is not a collision layer of phi-names.d.ts.
    this.scene.spawn({ collider2d: { mask: ['ghost'] } });
  }
}

export const used = { jumping, dashed, back, moveX, move };

export class LayerRay extends Component {
  override onFixedUpdate(): void {
    const hit = Physics.intersectRay(Vector3.Zero, new Vector3(1, 0, 0), 10, {
      mask: ['world'],
      exclude: [this.entity],
    });
    if (hit) {
      const entityName: string = hit.entity.name;
      this.entity.name = entityName;
    }
    // @ts-expect-error 'ghost' is not a layer of phi-names.d.ts.
    Physics.intersectRay(Vector3.Zero, Vector3.Up, 10, { mask: ['ghost'] });
  }
}
