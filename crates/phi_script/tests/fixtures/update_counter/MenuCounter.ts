import { UpdateCounter } from "./UpdateCounter";

/** An update counter that also runs while the game is paused, as a pause menu does. */
export class MenuCounter extends UpdateCounter {
  static runsWhenPaused = true;
}
