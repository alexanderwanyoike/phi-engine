import { Input } from 'phi-engine/input';
import { Scene } from 'phi-engine/scene';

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

export const used = { jumping, dashed, back, moveX, move };
