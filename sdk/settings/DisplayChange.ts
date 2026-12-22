/**
 * The state of the last change of the window. It is `none` before the first change. A change that
 * is `waiting` goes back at the end of its time, if nobody calls `Display.confirm()`.
 *
 * A change is `reverted` because of the player (`Display.revert()`), the end of the time, a mode
 * that the system refused, or a window that closed.
 */
export type DisplayChange =
  | { readonly state: 'none' | 'kept' }
  | { readonly state: 'waiting'; readonly secondsLeft: number }
  | {
      readonly state: 'reverted';
      readonly reason: 'player' | 'timeout' | 'refused' | 'window-lost';
    };
