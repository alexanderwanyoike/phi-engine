import type { InputDevice } from 'phi-engine/input';

/**
 * The names of the controls of Lampwarden on one device, for the player. The scripts cannot
 * read the bindings, so these names must match phi.toml and, for pause, the default pause
 * action of the engine.
 */
export interface DeviceControls {
  move: string;
  sprint: string;
  light: string;
  pause: string;
}

const KEYBOARD: DeviceControls = {
  move: 'WASD or arrow keys',
  sprint: 'Shift',
  light: 'Space',
  pause: 'Esc',
};

const GAMEPAD: DeviceControls = {
  move: 'left stick',
  sprint: 'B',
  light: 'A',
  pause: 'Start',
};

/** The mouse cannot move the warden, so a player with a mouse gets the keyboard controls. */
export function controlsFor(device: InputDevice): DeviceControls {
  return device === 'gamepad' ? GAMEPAD : KEYBOARD;
}
