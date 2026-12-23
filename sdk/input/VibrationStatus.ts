/** Tells if a pulse can play. `off` means that the player set the strength to 0. */
export type VibrationStatus = 'ready' | 'off' | 'no-gamepad' | 'no-motors' | 'unsupported';
