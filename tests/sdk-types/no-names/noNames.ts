import { Input } from 'phi-engine/input';
import { Scene } from 'phi-engine/scene';

// This project has no phi-names.d.ts, so each name type is empty and no name is valid.

// @ts-expect-error Without phi-names.d.ts, 'jump' is not an action.
Input.action('jump');

// @ts-expect-error Without phi-names.d.ts, 'jump' is not an action.
Input.actionJustPressed('jump');

// @ts-expect-error Without phi-names.d.ts, 'jump' is not an action.
Input.actionJustReleased('jump');

// @ts-expect-error Without phi-names.d.ts, 'move_x' is not an axis.
Input.axis('move_x');

// @ts-expect-error Without phi-names.d.ts, 'move_x' and 'move_z' are not axes.
Input.vector('move_x', 'move_z');

// @ts-expect-error Without phi-names.d.ts, 'scenes/main.scn' is not a scene.
Scene.change('scenes/main.scn');
