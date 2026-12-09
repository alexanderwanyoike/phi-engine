import { Input, Key, Press } from "phi-engine/input";
import type { Transform2D } from "phi-engine/scene";

/**
 * Counts what one phase sees of the jump action and the Space key. x counts the jump presses,
 * y the jump releases, and the rotation the updates with Space down.
 */
export function countButtons(counts: Transform2D): void {
  if (Input.action("jump", Press.WasPressed)) counts.x += 1;
  if (Input.action("jump", Press.WasReleased)) counts.y += 1;
  if (Input.key(Key.Space, Press.IsDown)) counts.rotation += 1;
  counts.scaleX = Input.key(Key.Space, Press.HeldTime);
}
