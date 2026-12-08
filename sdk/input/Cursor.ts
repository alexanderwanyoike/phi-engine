/** The cursor modes and states of the game. */
export const Cursor = Object.freeze({
  Free: 'free',
  Hidden: 'hidden',
  Locked: 'locked',
  /** The game requests Locked, but the lock waits for the host or the player. */
  Pending: 'pending',
} as const);
