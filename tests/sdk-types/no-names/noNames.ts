import type { Animator } from 'phi-engine/animation';
import { Input, Press } from 'phi-engine/input';
import { Scene } from 'phi-engine/scene';

// This project has no phi-names.d.ts, so each name type is empty and no name is valid.

// @ts-expect-error Without phi-names.d.ts, 'jump' is not an action.
Input.action('jump', Press.IsDown);

// @ts-expect-error Without phi-names.d.ts, 'move_x' is not an axis.
Input.axis('move_x');

// @ts-expect-error Without phi-names.d.ts, 'move_x' and 'move_z' are not axes.
Input.vector('move_x', 'move_z');

// @ts-expect-error Without phi-names.d.ts, 'scenes/main.scn' is not a scene.
Scene.change('scenes/main.scn');

declare const animator: Animator;
// @ts-expect-error Without phi-names.d.ts, 'contact' is not a marker.
animator.onMarker('contact', () => {});
