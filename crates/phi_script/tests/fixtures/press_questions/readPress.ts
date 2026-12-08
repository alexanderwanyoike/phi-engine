import { Input, Press } from "phi-engine/input";
import type { Transform2D } from "phi-engine/scene";

const heldForTwoSteps = Press.HeldFor(0.027);
const pressedWithinTwoSteps = Press.PressedWithin(0.034);

export function readPress(values: Transform2D): void {
  values.x = Number(Input.action("jump", Press.IsDown));
  values.y = Number(Input.action("jump", Press.WasPressed));
  values.rotation = Number(Input.action("jump", Press.WasReleased));
  values.scaleX = Input.action("jump", Press.HeldTime);
  values.scaleY = Number(Input.action("jump", heldForTwoSteps));
  values.z = Number(Input.action("jump", pressedWithinTwoSteps));
}

export function checkQuestions(): void {
  const questions = [
    Press.IsDown, Press.WasPressed, Press.WasReleased, Press.HeldTime,
    heldForTwoSteps, pressedWithinTwoSteps,
  ];
  if (!Object.isFrozen(Press) || questions.some((question) => !Object.isFrozen(question))) {
    throw new Error("Press and its questions must be frozen");
  }
  for (const seconds of [-1, Infinity, NaN]) {
    checkRangeError("PressedWithin", Press.PressedWithin, seconds);
    checkRangeError("HeldFor", Press.HeldFor, seconds);
  }
}

function checkRangeError(name: string, ask: (seconds: number) => unknown, seconds: number): void {
  const expected = `Press.${name} needs a time of 0 seconds or more, such as 0.5. It got ${seconds}.`;
  try {
    ask(seconds);
  } catch (error) {
    if (error instanceof RangeError && error.message === expected) return;
    throw error;
  }
  throw new Error(`Expected RangeError with message: ${expected}`);
}
