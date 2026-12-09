import { Cursor, Input, type CursorMode, type CursorState } from 'phi-engine/input';

const mode: CursorMode = Cursor.Locked;
export const state: CursorState = Input.cursor();
Input.setCursor(mode);
Input.setCursor(Cursor.Hidden, { freeInMenus: false });

// @ts-expect-error Pending is a state, not a mode.
Input.setCursor(Cursor.Pending);
// @ts-expect-error The mode has a typed vocabulary.
Input.setCursor('lock');
// @ts-expect-error Cursor values are read-only.
Cursor.Locked = Cursor.Free;
