---
title: Add a pause menu
---

# Add a pause menu

The `pause` action pauses the game. Its keys are Escape and Start on a gamepad, unless your game binds `pause` in `phi.toml`. This page uses the pause menu of Lampwarden. It has Resume, Settings, Restart and Title.

The code on this page is the code of the game in `examples/lampwarden`. CI runs this game and its menus, so the code is always correct for this version of Phi.

## What a pause stops

While the game is paused:

- `onFixedUpdate()` does not run, and the game time does not increase.
- `onUpdate()` runs only on the components that have `static runsWhenPaused = true`. A pause menu must have it.
- Button callbacks run on all components.

`Game.pauseReason` tells why the game is paused. It is `'game'` when the player or a script paused the game. It is `'focus'` when the window lost the focus. The window resumes a focus pause by itself. The reason is `'loading'` while assets load. A pause menu must not open for either of these reasons.

## Make the menu panel

All the menus of Lampwarden use the same panel:

<<< ../../examples/lampwarden/scripts/menuLayer.ts

A modal layer keeps the focus in its buttons. While it is visible, the scripts do not see the game actions. Thus the press that selects Resume does not also light a lamp. `order` puts the menu over the HUD.

## Open and close the menu

<<< ../../examples/lampwarden/scripts/PauseMenu.ts

- The menu starts hidden, with `visible: false`. `onUpdate()` shows it when `Game.pauseReason` is `'game'`.
- The press that pauses the game must not also close the menu. Thus a press of `ui_back` or `pause` goes back only while the menu is already on the screen.
- `Game.resume()` ends the pause. `Game.paused` changes on the next step.
- Title changes the scene. See [Make a menu scene](./menu-scene).
- `show()` and `hide()` make the music quieter while the menu is open. See [Add music and sound effects](./audio#lower-the-music-in-the-pause-menu).

The player moves the focus with the arrow keys, the D-pad or the left stick, and presses a button with Enter, Space or A. A click also presses a button.

## Add settings

The Settings button opens a second menu in the place of the pause menu:

<<< ../../examples/lampwarden/scripts/SettingsMenu.ts

- A `Choice` selects one option of a list. Left and right change the option.
- `Settings.textScale` is the text size of the player, from 1 to 2. All text grows by this scale. It stays when the scene changes.
- `busSlider()` makes a `Slider` for the volume of the music bus and of the effects bus. See [Add music and sound effects](./audio#give-the-player-a-slider-for-each-bus).
- `Back` and Escape save the settings, close them and show the pause menu again. See [Keep the settings of the player](./settings), which also has the display page.

## Do it in your project

1. Make a function such as `menuLayer()` that puts your buttons in a modal layer.
2. Make a component with `static runsWhenPaused = true`. In `onStart()`, add the layer with `visible: false`.
3. In `onUpdate()`, show the layer when `Game.pauseReason` is `'game'`. Hide it in the other cases.
4. Give the component to an entity in your game scene.
5. Run the game and press Escape. Press Escape again, or select Resume, to resume.
