---
title: Keep the settings of the player
---

# Keep the settings of the player

A player sets the text size, the volumes, the gamepad vibration and the display one time, and wants the same values at the next start. `Settings.save()` saves all of them. Phi uses them again before the first step of the game, so your game has no code to load them.

The code on this page is the code of the 3D game in `examples/lampwarden`. CI runs its menus on the desktop, so the code is always correct for this version of Phi. A 2D game can use the same menus.

## Make the settings menu

The title and the pause menu open the same settings:

<<< ../../examples/lampwarden/scripts/SettingsMenu.ts

- `Settings.textScale` and `Audio.bus(name).volume` change the game at once, so the player sees and hears each change.
- `Settings.vibration` also changes at once. [Make the gamepad vibrate](./vibration) shows its slider.
- `close()` saves when the player goes back. One save writes all the settings, so the menu does not save each change.
- `open()` reads the values again, because a tool or another menu can change them while the menu is closed.
- A saved value can be between two options, such as a text size of 140%. The menu shows the nearest option, and it changes the setting only when the player selects an option.

The title and the pause menu call `back()` for Escape and the east button of a gamepad, and `update()` in each step.

A save can fail, for example when the disk is full. Then `Settings.saveState.state` is `failed`, and the values stay only until the game closes. A small panel below the menu tells this to the player:

<<< ../../examples/lampwarden/scripts/SaveNotice.ts

## Show only what the display supports

The settings of the window have a page of their own, so each page is small enough for a text size of 200%:

![The display page of Lampwarden with the window mode and the resolution](/guide/settings-display-page.webp)

One function makes the rows of the page:

<<< ../../examples/lampwarden/scripts/displayRows.ts

- `Display.supports` tells what works on this computer or in this browser. The page has a row only for these options.
- The `id` of a monitor is not for players. It can be a long technical name. Show the position and the size, such as `Monitor 1 (2560 x 1440)`.
- `Display.current.monitor` is `null` until the player selects a monitor or moves the window. The Monitor row then shows `Display.windowMonitor`, the monitor that has the window. The system can open the window on a monitor that is not the primary one.
- The choice of a resolution only selects it. The button applies it, so the player can go past a mode that does not work.

The page makes new rows each time that it opens and when a change waits for an answer, because each monitor has its own list of modes and a browser possibly does not start fullscreen:

<<< ../../examples/lampwarden/scripts/DisplayMenu.ts

`Display` can also change vsync, the frame limit and the size of the window. [Change the display](https://github.com/alexanderwanyoike/phi-engine/blob/dev/docs/SCRIPTING.md#change-the-display) has all its values.

## Let the player keep or revert a change

A wrong video mode can give a black screen, and then the player cannot go back in the menu. So a change of the window waits for `Display.confirm()`. With no confirm, the old window comes back after 15 seconds:

![The prompt of Lampwarden with Keep, Revert and the time that is left](/guide/settings-prompt.webp)

<<< ../../examples/lampwarden/scripts/DisplayPrompt.ts

- `Display.change` has the state and the time that is left. The time also runs while the game is paused.
- Keep calls `Display.confirm()` and then `Settings.save()`. A save before the confirm writes the old window.
- Revert and Escape call `Display.revert()`.
- The prompt is in the place of the page, so the player answers it before Back. If the menu closes with no answer, for example when a tool resumes the game, `close()` brings the old window back.

## Know the rules of a browser

- A page can change only between `windowed` and `fullscreen`. It has no list of modes and no monitors, so the menu has no rows for them, and `Display.windowMonitor` is `null`.
- A browser starts fullscreen only after a click or a key press. The press of a gamepad does not count, so the prompt asks for a click or a key.
- Escape leaves fullscreen. During the wait, this is a revert.
- After a reload, the text size and the volumes are there at once. Saved fullscreen starts at the first click or key press.
- A page in a frame from a different origin needs `allow="fullscreen"` on the frame. Without it, `Display.supports.windowModes` has only `windowed`, and the menu does not show the display.

## Leave the volume of a bus to the player

`Settings.save()` writes the volume that each bus has. If the pause menu fades the `music` bus to 0.3, a save in the pause keeps 0.3, and the music is too quiet at the next start. So a game changes a bus only from the settings of the player. For an effect of the game, change the volume of the sound. See [Lower the music in the pause menu](./audio#lower-the-music-in-the-pause-menu).

## Do it in your project

1. Make a menu with a `Choice` for the text size and a `Slider` for each bus.
2. Make a row for each option of `Display.supports` that your game needs.
3. Add the prompt with the time that is left, Keep and Revert.
4. Call `Settings.save()` in Back and in Keep.
5. Run the game, change the settings, close the game and start it again. The settings are still there.
6. To test with no change to your own settings, run `phi run <project> --saves <dir>` with an empty folder.
