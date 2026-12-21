---
title: Show a HUD
---

# Show a HUD

A HUD shows the state of the game while the player plays. This page uses the HUD of Lampwarden, in the top-left corner of the game scene. It shows the night, the oil in the lantern and the lamps that burn.

The code on this page is the code of the game in `examples/lampwarden`. CI runs this game, so the code is always correct for this version of Phi.

## Make the elements

A component makes its HUD from the elements in `phi-engine/ui`. This is the HUD component of Lampwarden:

<<< ../../examples/lampwarden/scripts/StatusDisplay.ts

`onStart()` makes the elements one time and keeps the elements that change:

- A `Layer` is the root of a tree of elements. Its `anchor` is the point of the screen where it stays. Layers stay 32 UI units from the edges of the screen.
- A `Column` puts its elements one below the other. A `Row` puts them side by side. `padding`, `gap` and `align` set the space and the alignment. `background` gives the panel a colour.
- A `Text` has a size token: `body`, `heading` or `title`, or a letter height from 18 to 160 UI units. There are no smaller sizes, so all text is easy to read. The night is in the Bangers font of the game. See [Use your own fonts](./fonts) for font files, outlines and glowing text.
- A `Bar` shows a value from 0 to 1, such as the oil. `fill` is the colour of the full part.
- An `Icon` is a simple shape: `circle`, `square`, `diamond`, `triangle` or `check`.
- `Theme` gives the default colours and sizes, such as `Theme.panel` and `Theme.barFill`.
- `this.ui.add()` puts the layer on the screen. The component owns the layer, and Phi removes it when the component is destroyed.

Lengths are in UI units. A UI unit is one pixel on a 1920 by 1080 window, and Phi scales the interface for other sizes. Interface colours are sRGB values, as in CSS. Scene colours are linear values.

## Change the elements in each frame

`onUpdate()` sets the values of the elements in each frame. Phi sends a value to the engine only when it changes, so you do not need to compare the old and the new values. In each frame where an element changed, the engine lays out the interface again. CI measures the time of this work for this HUD, and fails if the median frame uses more than 0.5 ms.

The HUD reads the state of the game from other components. In `onStart()`, `this.scene.findAllWith()` finds them. `findComponent()` is a small function of Lampwarden that gives the first one.

## Add the HUD to the scene

Register the component in `scripts/index.ts`, as each component. Then give it to an entity in the scene file. In `scenes/main.scn`, the entity with the name `StatusDisplay` has the `StatusDisplay` component. It has no mesh, because only its component is necessary.

That entity also has two more HUD components:

- `ControlHelp` shows the controls of the device that the player used last, from `Input.lastDevice`.
- `LightPrompt` tells the player which button to hold near a lamp. Its bar fills while the player holds the button.

## Do it in your project

1. Make a component that extends `Component`, as `StatusDisplay` does.
2. In `onStart()`, make a `Layer` with a `Column` and the elements that you need. Keep each element that changes in a field.
3. In `onUpdate()`, set the `text` or `value` of these elements from the state of your game.
4. Register the component, and give it to an entity in your scene.
5. Run the game, or save an image of it:

```bash
phi run . --screenshot hud.png --frames 60
```

Add `--size 1920x1080` or `--size 1280x720` to make sure that the HUD stays on the screen at each size.
