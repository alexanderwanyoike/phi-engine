import type { Cursor } from './Cursor';

export type CursorState = (typeof Cursor)[keyof typeof Cursor];
