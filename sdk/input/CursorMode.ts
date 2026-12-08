import type { Cursor } from './Cursor';
import type { CursorState } from './CursorState';

export type CursorMode = Exclude<CursorState, typeof Cursor.Pending>;
