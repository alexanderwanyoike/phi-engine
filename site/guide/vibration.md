---
title: Make the gamepad vibrate
---

# Make the gamepad vibrate

A game makes the gamepad vibrate with short pulses. A pulse tells the player about a hit, an empty shield or a new setting. This page uses the pulses of Lampwarden (3D) and Neon Survivors (2D).

The code on this page is the code of the games in `examples/lampwarden` and `examples/neon_survivors`. CI runs the pulses and the menus of both games on the desktop with simulated gamepads. Before each release, CI also runs the vibration of the browser engine in Chromium with a simulated gamepad.

## Play one pulse

`Input.vibrate(pulse)` plays a pulse on the gamepad that the player used last. A pulse is the same in 2D and in 3D. Keep the pulses of a game in one file, next to its sounds.

Lampwarden plays one pulse when a Gloom hits the warden, and one pulse when the player changes the strength:

<<< ../../examples/lampwarden/scripts/pulses.ts

`attack()` of a Gloom plays the pulse after the sound of the hit:

<<< ../../examples/lampwarden/scripts/Gloom.ts#gloom-hit

Neon Survivors plays one pulse for each hit on the ship. The hit that empties the shield plays a stronger pulse in place of it:

<<< ../../examples/neon_survivors/scripts/pulses.ts

- A pulse has a time in `seconds`, more than 0 and at most 5.
- A pulse has one `strength` for both motors, or a `low` and a `high` level. Each value is from 0 to 1.
- A wrong value gives an error at the call, with a correct example.
- A pulse adds to the pulses that play now, up to 1 for each motor.
- `Input.stopVibration()` stops all pulses.

## Use the two motors

A gamepad has two motors:

- `low` is the large motor in the left grip. It gives a heavy push, such as the hit of a Gloom.
- `high` is the small motor in the right grip. It gives a light buzz, such as the glass of the lantern.

The Gloom hit uses `low: 0.9` and `high: 0.35`, so the player feels a push and a small rattle. Use `strength` when the two motors must have the same level.

## Read the status

`Input.vibration` tells if a pulse can play:

| Status        | Meaning                                               |
| ------------- | ----------------------------------------------------- |
| `ready`       | A pulse can play.                                     |
| `off`         | The player set the strength to 0.                     |
| `no-gamepad`  | No gamepad is connected.                              |
| `no-motors`   | The gamepad has no motors.                            |
| `unsupported` | This system or browser cannot make a gamepad vibrate. |

- A pulse that cannot play does nothing and gives no error. The status is different on each computer, so call `Input.vibrate` in the game rules and use the status only for menus.
- A pause, a window with no focus or a load can also end a pulse. The status does not show these cases.

## Let the player set the strength

`Settings.vibration` from `phi-engine/settings` is the strength of the player, from 0 (off) to 1. It multiplies each pulse, also the pulses that play now. `Settings.save()` keeps it.

The settings of Lampwarden have a slider for it:

<<< ../../examples/lampwarden/scripts/vibrationSlider.ts

- The slider plays a short pulse at each change, so the player feels the new strength.
- A drag gives many changes. The stop before each pulse keeps only the last pulse.
- A system with the status `unsupported` cannot vibrate, so [the settings menu](./settings) has no slider there. A player can connect a gamepad later, so the status `no-gamepad` keeps the slider.

## Check the pulses with an agent or a test

The engine keeps the last 256 pulses with their fixed step in a log, also with no gamepad. So a test or an agent can check one pulse for each hit, and no pulse for a miss.

The agent tools call the same functions as the scripts:

- `input_vibration`, or `phi rpc vibration`, reads the status, the motor levels and the log.
- `input_vibrate`, or `phi rpc vibrate --strength 0.35 --seconds 0.1`, plays a pulse.
- `input_stop_vibration`, or `phi rpc stop-vibration`, stops all pulses.
- `settings_set` with `vibration`, or `phi rpc settings-set --vibration 0.5`, sets the strength of the player.

[MCP_SPEC.md](https://github.com/alexanderwanyoike/phi-engine/blob/dev/docs/MCP_SPEC.md) gives all the fields.

## Where vibration works

- On the desktop, a pulse plays on Linux and Windows. macOS gives `unsupported`.
- In a browser, a pulse plays in Chrome, Edge and Safari. Firefox gives `unsupported`.
- A desktop window that never had the focus plays no pulse.
- The engine stops the motors when the game ends, and when the window or the page loses the focus.

Nobody checked Safari, Windows or a real gamepad yet. We plan to test them.

[Gamepad vibration](https://github.com/alexanderwanyoike/phi-engine/blob/dev/docs/SCRIPTING.md#gamepad-vibration) in the script reference gives all the rules.
