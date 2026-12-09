import { Input, Key, Press, type KeyName } from 'phi-engine/input';

const space: KeyName = Key.Space;
const heldTime: number = Input.key(space, Press.HeldTime);
const pressed: boolean = Input.key(Key.Tab, Press.WasPressed);

// @ts-expect-error Space2 is outside the set of keys.
Input.key('Space2', Press.IsDown);

// @ts-expect-error The key names use the spelling of the Key values.
Input.key('space', Press.IsDown);

// @ts-expect-error A key query needs a question.
Input.key(Key.Space);

// @ts-expect-error A key query uses Input.key with a Press question.
export type RemovedKeyDown = (typeof Input)['keyDown'];

export const answers = { heldTime, pressed };
