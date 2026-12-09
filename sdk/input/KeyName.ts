import type { Key } from './Key';

/** The name of a keyboard key in Phi. Use a value from `Key`. */
export type KeyName = (typeof Key)[keyof typeof Key];
