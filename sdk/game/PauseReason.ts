/**
 * Why the game is paused. `'game'` means that a script called `Game.pause()`, or that the player
 * pressed the `pause` action. `'focus'` means that the window or the page lost the focus, or that
 * the player cannot see it. The game resumes from a focus pause when the focus comes back.
 */
export type PauseReason = 'game' | 'focus';
