import { Input, Press } from 'phi-engine/input';

const heldTime: number = Input.action('dash', Press.HeldTime);
const inBuffer: boolean = Input.action('jump', Press.PressedWithin(0.12));

// @ts-expect-error HeldTime gives a number.
const heldAsBoolean: boolean = Input.action('dash', Press.HeldTime);

// @ts-expect-error HeldFor needs a time to make a question.
Input.action('jump', Press.HeldFor);

// @ts-expect-error PressedWithin needs a time to make a question.
Input.action('jump', Press.PressedWithin);

// @ts-expect-error Each action query needs a question.
Input.action('jump');

// @ts-expect-error Use a question from Press.
Input.action('jump', 'WasPressed');

export const answers = { heldTime, inBuffer, heldAsBoolean };
