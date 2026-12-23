/**
 * Tells if the gamepad and the strength of the player permit a pulse. `off` means that the player
 * set the strength to 0. A pause, no focus or a held load does not show here.
 */
export type VibrationStatus = 'ready' | 'off' | 'no-gamepad' | 'no-motors' | 'unsupported';
